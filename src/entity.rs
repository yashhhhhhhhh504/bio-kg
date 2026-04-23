//! Strongly-typed biological entity types.
//!
//! Entity types are aligned with the biomedical domains evaluated in the
//! AutoBioKG paper (DDI, ChemProt, BioRED) and cover the most common
//! biological entities encountered in knowledge graph construction.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

// ---------------------------------------------------------------------------
// Property value (extensible metadata on any entity)
// ---------------------------------------------------------------------------

/// A dynamically-typed property value that can be attached to any entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PropertyValue {
 String(String),
 Integer(i64),
 Float(f64),
 Boolean(bool),
 List(Vec<PropertyValue>),
}

impl fmt::Display for PropertyValue {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 match self {
 PropertyValue::String(s) => write!(f, "{s}"),
 PropertyValue::Integer(i) => write!(f, "{i}"),
 PropertyValue::Float(v) => write!(f, "{v}"),
 PropertyValue::Boolean(b) => write!(f, "{b}"),
 PropertyValue::List(items) => {
 write!(f, "[")?;
 for (i, item) in items.iter().enumerate() {
 if i > 0 {
 write!(f, ", ")?;
 }
 write!(f, "{item}")?;
 }
 write!(f, "]")
 }
 }
 }
}

// ---------------------------------------------------------------------------
// Entity type discriminant (for queries / pattern matching)
// ---------------------------------------------------------------------------

/// Lightweight enum used in queries to filter by entity category
/// without requiring a full data payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntityType {
 Gene,
 Protein,
 Chemical,
 Drug,
 Disease,
 Pathway,
 Variant,
 CellType,
 Organism,
 OntologyTerm,
 Custom,
}

impl fmt::Display for EntityType {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "{self:?}")
 }
}

// ---------------------------------------------------------------------------
// Core entity enum
// ---------------------------------------------------------------------------

/// A biological entity with typed variants and extensible properties.
///
/// Each variant carries a domain-specific data payload. The [`Custom`]
/// variant provides an escape hatch for entities that don't fit the
/// predefined categories.
///
/// # Paper alignment
///
/// Entity types cover the benchmarks from the AutoBioKG paper:
/// - **DDI** → [`Drug`](BioEntity::Drug)
/// - **ChemProt** → [`Chemical`](BioEntity::Chemical), [`Protein`](BioEntity::Protein)
/// - **BioRED** → [`Gene`](BioEntity::Gene), [`Disease`](BioEntity::Disease), [`Variant`](BioEntity::Variant)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BioEntity {
 Gene(GeneData),
 Protein(ProteinData),
 Chemical(ChemicalData),
 Drug(DrugData),
 Disease(DiseaseData),
 Pathway(PathwayData),
 Variant(VariantData),
 CellType(CellTypeData),
 Organism(OrganismData),
 OntologyTerm(OntologyTermData),
 Custom(CustomEntity),
}

impl BioEntity {
 /// Returns the unique identifier for this entity.
 pub fn id(&self) -> &str {
 match self {
 BioEntity::Gene(d) => &d.id,
 BioEntity::Protein(d) => &d.id,
 BioEntity::Chemical(d) => &d.id,
 BioEntity::Drug(d) => &d.id,
 BioEntity::Disease(d) => &d.id,
 BioEntity::Pathway(d) => &d.id,
 BioEntity::Variant(d) => &d.id,
 BioEntity::CellType(d) => &d.id,
 BioEntity::Organism(d) => &d.id,
 BioEntity::OntologyTerm(d) => &d.id,
 BioEntity::Custom(d) => &d.id,
 }
 }

 /// Returns the human-readable name (if available).
 pub fn name(&self) -> Option<&str> {
 match self {
 BioEntity::Gene(d) => d.symbol.as_deref(),
 BioEntity::Protein(d) => d.name.as_deref(),
 BioEntity::Chemical(d) => d.name.as_deref(),
 BioEntity::Drug(d) => d.name.as_deref(),
 BioEntity::Disease(d) => d.name.as_deref(),
 BioEntity::Pathway(d) => d.name.as_deref(),
 BioEntity::Variant(d) => Some(&d.description),
 BioEntity::CellType(d) => d.name.as_deref(),
 BioEntity::Organism(d) => d.name.as_deref(),
 BioEntity::OntologyTerm(d) => Some(&d.name),
 BioEntity::Custom(d) => d.name.as_deref(),
 }
 }

 /// Returns the [`EntityType`] discriminant for this entity.
 pub fn entity_type(&self) -> EntityType {
 match self {
 BioEntity::Gene(_) => EntityType::Gene,
 BioEntity::Protein(_) => EntityType::Protein,
 BioEntity::Chemical(_) => EntityType::Chemical,
 BioEntity::Drug(_) => EntityType::Drug,
 BioEntity::Disease(_) => EntityType::Disease,
 BioEntity::Pathway(_) => EntityType::Pathway,
 BioEntity::Variant(_) => EntityType::Variant,
 BioEntity::CellType(_) => EntityType::CellType,
 BioEntity::Organism(_) => EntityType::Organism,
 BioEntity::OntologyTerm(_) => EntityType::OntologyTerm,
 BioEntity::Custom(_) => EntityType::Custom,
 }
 }
}

impl fmt::Display for BioEntity {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 let name = self.name().unwrap_or("?");
 write!(f, "{}({}:{})", self.entity_type(), self.id(), name)
 }
}

// ---------------------------------------------------------------------------
// Data payloads for each entity type
// ---------------------------------------------------------------------------

/// Gene entity data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneData {
 /// Unique identifier (e.g., "ENSG00000141510", "NCBIGene:7157").
 pub id: String,
 /// Official gene symbol (e.g., "TP53").
 pub symbol: Option<String>,
 /// Full gene name.
 pub full_name: Option<String>,
 /// Organism (e.g., "Homo sapiens").
 pub organism: Option<String>,
 /// Chromosomal location (e.g., "17p13.1").
 pub chromosome: Option<String>,
 /// Cross-references to external databases.
 pub xrefs: Vec<String>,
 /// Extensible properties.
 pub properties: HashMap<String, PropertyValue>,
}

impl GeneData {
 /// Create a new gene with just an ID.
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 symbol: None,
 full_name: None,
 organism: None,
 chromosome: None,
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }

 /// Builder: set gene symbol.
 pub fn with_symbol(mut self, symbol: impl Into<String>) -> Self {
 self.symbol = Some(symbol.into());
 self
 }

 /// Builder: set organism.
 pub fn with_organism(mut self, organism: impl Into<String>) -> Self {
 self.organism = Some(organism.into());
 self
 }
}

/// Protein entity data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProteinData {
 /// Unique identifier (e.g., "UniProt:P04637").
 pub id: String,
 /// Protein name (e.g., "Cellular tumor antigen p53").
 pub name: Option<String>,
 /// UniProt accession.
 pub accession: Option<String>,
 /// Organism.
 pub organism: Option<String>,
 /// Amino acid sequence (optional, can be very large).
 pub sequence: Option<String>,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl ProteinData {
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 accession: None,
 organism: None,
 sequence: None,
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }

 pub fn with_name(mut self, name: impl Into<String>) -> Self {
 self.name = Some(name.into());
 self
 }
}

/// Chemical compound entity (aligned with ChemProt benchmark).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChemicalData {
 /// Unique identifier (e.g., "ChEBI:15365", "PubChem:2244").
 pub id: String,
 /// Common name (e.g., "Aspirin").
 pub name: Option<String>,
 /// Chemical formula (e.g., "C9H8O4").
 pub formula: Option<String>,
 /// InChI key.
 pub inchi_key: Option<String>,
 /// SMILES string.
 pub smiles: Option<String>,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl ChemicalData {
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 formula: None,
 inchi_key: None,
 smiles: None,
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }

 pub fn with_name(mut self, name: impl Into<String>) -> Self {
 self.name = Some(name.into());
 self
 }
}

/// Drug entity (aligned with DDI benchmark).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrugData {
 /// Unique identifier (e.g., "DrugBank:DB00945").
 pub id: String,
 /// Drug name (e.g., "Aspirin").
 pub name: Option<String>,
 /// Drug category / class.
 pub category: Option<String>,
 /// Mechanism of action.
 pub mechanism: Option<String>,
 /// ATC codes.
 pub atc_codes: Vec<String>,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl DrugData {
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 category: None,
 mechanism: None,
 atc_codes: Vec::new(),
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }

 pub fn with_name(mut self, name: impl Into<String>) -> Self {
 self.name = Some(name.into());
 self
 }
}

/// Disease entity (aligned with BioRED benchmark).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiseaseData {
 /// Unique identifier (e.g., "DOID:14566", "OMIM:191170").
 pub id: String,
 /// Disease name (e.g., "Li-Fraumeni syndrome").
 pub name: Option<String>,
 /// ICD codes.
 pub icd_codes: Vec<String>,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl DiseaseData {
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 icd_codes: Vec::new(),
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }

 pub fn with_name(mut self, name: impl Into<String>) -> Self {
 self.name = Some(name.into());
 self
 }
}

/// Biological pathway entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathwayData {
 /// Unique identifier (e.g., "KEGG:hsa04115", "Reactome:R-HSA-69580").
 pub id: String,
 /// Pathway name.
 pub name: Option<String>,
 /// Source database.
 pub source: Option<String>,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl PathwayData {
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 source: None,
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }

 pub fn with_name(mut self, name: impl Into<String>) -> Self {
 self.name = Some(name.into());
 self
 }
}

/// Genetic variant entity (e.g., EGFR L858R from the paper).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VariantData {
 /// Unique identifier (e.g., "rs28934578", "ClinVar:12345").
 pub id: String,
 /// HGVS notation or free-text description (e.g., "L858R").
 pub description: String,
 /// Gene this variant belongs to.
 pub gene_id: Option<String>,
 /// Variant type (missense, nonsense, frameshift, etc.).
 pub variant_type: Option<String>,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl VariantData {
 pub fn new(id: impl Into<String>, description: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 description: description.into(),
 gene_id: None,
 variant_type: None,
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }
}

/// Cell type entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellTypeData {
 /// Unique identifier (e.g., "CL:0000235").
 pub id: String,
 /// Cell type name (e.g., "macrophage").
 pub name: Option<String>,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl CellTypeData {
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }

 pub fn with_name(mut self, name: impl Into<String>) -> Self {
 self.name = Some(name.into());
 self
 }
}

/// Organism entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrganismData {
 /// NCBI Taxonomy ID (e.g., "NCBITaxon:9606").
 pub id: String,
 /// Scientific name (e.g., "Homo sapiens").
 pub name: Option<String>,
 /// Common name (e.g., "Human").
 pub common_name: Option<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl OrganismData {
 pub fn new(id: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 common_name: None,
 properties: HashMap::new(),
 }
 }

 pub fn with_name(mut self, name: impl Into<String>) -> Self {
 self.name = Some(name.into());
 self
 }
}

/// Ontology term entity (for GO, HPO, DO, etc.).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OntologyTermData {
 /// Ontology term ID (e.g., "GO:0008150").
 pub id: String,
 /// Term name (e.g., "biological_process").
 pub name: String,
 /// Namespace (e.g., "biological_process", "cellular_component").
 pub namespace: Option<String>,
 /// Definition.
 pub definition: Option<String>,
 /// Whether this term is obsolete.
 pub is_obsolete: bool,
 pub xrefs: Vec<String>,
 pub properties: HashMap<String, PropertyValue>,
}

impl OntologyTermData {
 pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: name.into(),
 namespace: None,
 definition: None,
 is_obsolete: false,
 xrefs: Vec::new(),
 properties: HashMap::new(),
 }
 }
}

/// Custom entity for types not covered by the predefined variants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomEntity {
 /// Unique identifier.
 pub id: String,
 /// Optional name.
 pub name: Option<String>,
 /// User-defined entity type label.
 pub entity_type_label: String,
 pub properties: HashMap<String, PropertyValue>,
}

impl CustomEntity {
 pub fn new(id: impl Into<String>, entity_type_label: impl Into<String>) -> Self {
 Self {
 id: id.into(),
 name: None,
 entity_type_label: entity_type_label.into(),
 properties: HashMap::new(),
 }
 }
}
