# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-04-23

### Added
- **Composite Triplet model** following AutoBioKG paper: `(Subject:[Attribute], Relation:[Condition], Object:[Attribute])`
- **Strongly-typed entities**: Gene, Protein, Chemical, Drug, Disease, Pathway, Variant, CellType, Organism, OntologyTerm
- **Typed relations**: DDI (Increases, Decreases, Mechanism), ChemProt (Inhibitor, Substrate, Agonist), BioRED (AssociatedWith, CausativeFor), Ontology (IsA, PartOf), and more
- **Condition types**: Environmental, CellLine, Tissue, Temporal, Dosage, Experimental
- **Entity attributes**: mutation, site, isoform, cell_line
- **Provenance tracking**: source, confidence score, extraction method, source text
- **In-memory graph engine** backed by petgraph::StableGraph with O(1) entity ID lookup
- **OBO flat-file parser** for Gene Ontology, HPO, Disease Ontology
- **RDF/N-Triples** parser and writer with namespace management
- **Knowledge fusion pipeline**: DictionaryNormalizer + SynonymAligner (trait-based, extensible)
- **SPARQL-lite query DSL** via `bio_query!` macro
- **Ontology reasoning**: ancestor/descendant traversal, LCA, term depth, semantic similarity
- **Optional disk persistence** via sled (feature: `persistence`)
- **JSON serialization**: full graph round-trip via composite triplets
