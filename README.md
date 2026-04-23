# bio-kg

**A Rust-native biological knowledge graph primitive library implementing context-aware composite triplets.**

[![Crates.io](https://img.shields.io/crates/v/bio-kg.svg)](https://crates.io/crates/bio-kg)
[![Documentation](https://docs.rs/bio-kg/badge.svg)](https://docs.rs/bio-kg)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)

---

## Why bio-kg?

Every bioinformatics Rust project reinvents knowledge graph primitives. **bio-kg** provides a foundational crate — like what [petgraph](https://crates.io/crates/petgraph) is for generic graphs — specifically designed for biological entities, ontologies, and the nuanced context of biomedical research.

Based on the **AutoBioKG** paper (*"Automating Biomedical Knowledge Graph Construction For Context-aware Scientific Inference"*, Zheng et al., 2026), bio-kg implements **Composite Triplets** that preserve the biological context traditional KGs lose:

```
Traditional: (PTPMeg2, dephosphorylates, STAT3) loses context
bio-kg: (PTPMeg2, dephosphorylates [hypoxia], STAT3 [Tyr705]) preserves it
```

## Quick Start

```toml
[dependencies]
bio-kg = "0.1"
```

```rust
use bio_kg::prelude::*;

let mut graph = BioGraph::new();

// AutoBioKG paper example:
// "Under hypoxic conditions, PTPMeg2 dephosphorylates STAT3 at Tyr705"
graph.add_composite_triplet(CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(
 ProteinData::new("PTPMeg2").with_name("PTPMeg2"),
 )),
 CompositeRelation::new(BioRelation::Dephosphorylates)
 .with_condition(Condition::environmental("hypoxic conditions")),
 CompositeEntity::new(BioEntity::Protein(
 ProteinData::new("STAT3").with_name("STAT3"),
 ))
 .with_attribute(Attribute::site("Tyr705")),
)).unwrap();

// Query by experimental context
let results = bio_query!(graph,
 condition_type: Environmental,
 condition_value: "hypoxic"
);
assert_eq!(results.count(), 1);
```

## Features

| Feature | Description |
|---------|-------------|
| **Composite Triplets** | `(Subject:[Attr], Relation:[Cond], Object:[Attr])` — preserves mutations, cell lines, conditions |
| **Typed Entities** | Gene, Protein, Drug, Disease, Chemical, Variant, Pathway, CellType, Organism |
| **Typed Relations** | DDI, ChemProt, BioRED-aligned relation types + custom open IE |
| **Knowledge Fusion** | Entity normalization + relation alignment (dictionary/synonym-based, trait-extensible) |
| **OBO Parser** | Load Gene Ontology, HPO, Disease Ontology from OBO flat files |
| **RDF Support** | N-Triples parsing/writing, namespace management |
| **Query DSL** | `bio_query!` macro for declarative SPARQL-lite queries |
| **Ontology Reasoning** | Ancestor/descendant traversal, LCA, semantic similarity |
| **Persistence** | Optional sled-backed disk storage |

## Condition Types

Bio-kg captures the experimental context that matters:

```rust
Condition::environmental("hypoxic conditions") // Environmental
Condition::cell_line("HeLa") // Cell line
Condition::tissue("liver") // Tissue type
Condition::temporal("after 24h treatment") // Temporal
Condition::dosage("10μM") // Dosage
Condition::experimental("in vitro") // Experimental setup
```

## Entity Attributes

Preserve entity-specific context:

```rust
Attribute::mutation("L858R") // EGFR L858R
Attribute::site("Tyr705") // Phosphorylation site
Attribute::isoform("alpha") // Protein isoform
Attribute::cell_line("MCF-7") // Cell line context
```

## Query DSL

```rust
// Find all gene-disease associations with high confidence
let results = bio_query!(graph,
 subject_type: Gene,
 relation: AssociatedWith,
 object_type: Disease,
 min_confidence: 0.9
);

// Find interactions under specific conditions
let results = bio_query!(graph,
 condition_type: Environmental,
 condition_value: "hypoxia",
 limit: 10
);
```

## Loading Ontologies

```rust
use std::io::BufReader;
use std::fs::File;

let mut graph = BioGraph::new();
let file = File::open("go-basic.obo")?;
let count = graph.load_obo(BufReader::new(file))?;
println!("Loaded {count} ontology terms");

// Traverse hierarchy
let ancestors = graph.ancestors("GO:0006915"); // apoptotic process
let similarity = graph.semantic_similarity("GO:0006915", "GO:0012501");
```

## Cargo Features

```toml
bio-kg = "0.1" # Core features
bio-kg = { version = "0.1", features = ["persistence"] } # + disk storage
bio-kg = { version = "0.1", features = ["full"] } # All features
```

## Citation

If you use bio-kg in your research, please cite the AutoBioKG paper:

```bibtex
@article{zheng2026autobiokg,
 title={Automating Biomedical Knowledge Graph Construction For Context-aware Scientific Inference},
 author={Zheng, Yikai and Liu, Wanquan and Zeng, Bi and Feng, Yichun and Du, Xiawei and Zhou, Lu and Li, Yixue},
 journal={bioRxiv},
 year={2026},
 doi={https://doi.org/10.64898/2026.01.14.699420}
}
```

## License

Licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
