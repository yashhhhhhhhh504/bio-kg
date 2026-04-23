//! Composite Triplet model — the core innovation from the AutoBioKG paper.
//!
//! Traditional knowledge graphs use flat triplets: `(Head, Relation, Tail)`.
//! AutoBioKG introduces **Composite Triplets** that preserve context:
//!
//! ```text
//! (Subject: [Attribute], Relation: [Condition], Object: [Attribute])
//! ```
//!
//! # Paper example
//!
//! > *"Under hypoxic conditions, PTPMeg2 dephosphorylates its downstream
//! > target STAT3 at the Tyr705 site."*
//!
//! - **Traditional OIE**: `(PTPMeg2, dephosphorylates, STAT3)` — loses context
//! - **AutoBioKG**: `(PTPMeg2, dephosphorylates [hypoxic conditions], STAT3 [Tyr705])` — 

use crate::entity::BioEntity;
use crate::relation::BioRelation;

use serde::{Deserialize, Serialize};
use std::fmt;

// ---------------------------------------------------------------------------
// Composite Triplet
// ---------------------------------------------------------------------------

/// A context-aware composite triplet following the AutoBioKG schema.
///
/// ```text
/// (Subject: [Attributes], Relation: [Conditions], Object: [Attributes])
/// ```
///
/// # Examples
///
/// ```
/// use bio_kg::composite::*;
/// use bio_kg::entity::*;
/// use bio_kg::relation::*;
///
/// let triplet = CompositeTriplet::new(
/// CompositeEntity::new(BioEntity::Protein(
/// ProteinData::new("PTPMeg2").with_name("PTPMeg2"),
/// )),
/// CompositeRelation::new(BioRelation::Dephosphorylates)
/// .with_condition(Condition::environmental("hypoxic conditions")),
/// CompositeEntity::new(BioEntity::Protein(
/// ProteinData::new("STAT3").with_name("STAT3"),
/// ))
/// .with_attribute(Attribute::new("site", "Tyr705")),
/// );
///
/// assert_eq!(triplet.subject.entity.id(), "PTPMeg2");
/// assert_eq!(triplet.object.attributes[0].value, "Tyr705");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositeTriplet {
 /// The subject entity with optional attributes.
 pub subject: CompositeEntity,
 /// The relation with optional conditions.
 pub relation: CompositeRelation,
 /// The object entity with optional attributes.
 pub object: CompositeEntity,
 /// Provenance metadata (source, confidence, extraction method).
 pub provenance: Option<Provenance>,
}

impl CompositeTriplet {
 /// Create a new composite triplet.
 pub fn new(
 subject: CompositeEntity,
 relation: CompositeRelation,
 object: CompositeEntity,
 ) -> Self {
 Self {
 subject,
 relation,
 object,
 provenance: None,
 }
 }

 /// Attach provenance metadata.
 pub fn with_provenance(mut self, provenance: Provenance) -> Self {
 self.provenance = Some(provenance);
 self
 }

 /// Returns `true` if this triplet has any conditions on its relation.
 pub fn has_conditions(&self) -> bool {
 !self.relation.conditions.is_empty()
 }

 /// Returns `true` if this triplet has any attributes on subject or object.
 pub fn has_attributes(&self) -> bool {
 !self.subject.attributes.is_empty() || !self.object.attributes.is_empty()
 }

 /// Returns `true` if this triplet is context-aware (has conditions or attributes).
 pub fn is_context_aware(&self) -> bool {
 self.has_conditions() || self.has_attributes()
 }

 /// Convert to a flat (traditional) triplet by stripping context.
 pub fn to_flat(&self) -> (&BioEntity, &BioRelation, &BioEntity) {
 (
 &self.subject.entity,
 &self.relation.relation,
 &self.object.entity,
 )
 }

 /// Check if a specific condition type is present on this triplet.
 pub fn has_condition_type(&self, ct: &ConditionType) -> bool {
 self.relation
 .conditions
 .iter()
 .any(|c| &c.condition_type == ct)
 }

 /// Find all conditions matching a given type.
 pub fn conditions_of_type(&self, ct: &ConditionType) -> Vec<&Condition> {
 self.relation
 .conditions
 .iter()
 .filter(|c| &c.condition_type == ct)
 .collect()
 }
}

impl fmt::Display for CompositeTriplet {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "({}, {}, {})", self.subject, self.relation, self.object)
 }
}

// ---------------------------------------------------------------------------
// Composite Entity (entity + attributes)
// ---------------------------------------------------------------------------

/// A biological entity decorated with contextual attributes.
///
/// Attributes capture entity-specific context such as mutations
/// (e.g., EGFR \[L858R\]), phosphorylation sites (e.g., \[Tyr705\]),
/// isoforms, post-translational modifications, etc.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositeEntity {
 /// The core biological entity.
 pub entity: BioEntity,
 /// Contextual attributes attached to this entity.
 pub attributes: Vec<Attribute>,
}

impl CompositeEntity {
 /// Wrap a [`BioEntity`] in a composite container with no attributes.
 pub fn new(entity: BioEntity) -> Self {
 Self {
 entity,
 attributes: Vec::new(),
 }
 }

 /// Add an attribute to this entity.
 pub fn with_attribute(mut self, attr: Attribute) -> Self {
 self.attributes.push(attr);
 self
 }

 /// Add multiple attributes.
 pub fn with_attributes(mut self, attrs: Vec<Attribute>) -> Self {
 self.attributes.extend(attrs);
 self
 }

 /// Check if this entity has an attribute with the given key.
 pub fn has_attribute(&self, key: &str) -> bool {
 self.attributes.iter().any(|a| a.key == key)
 }

 /// Get the value of an attribute by key.
 pub fn get_attribute(&self, key: &str) -> Option<&str> {
 self.attributes
 .iter()
 .find(|a| a.key == key)
 .map(|a| a.value.as_str())
 }
}

impl fmt::Display for CompositeEntity {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "{}", self.entity)?;
 if !self.attributes.is_empty() {
 write!(f, " [")?;
 for (i, attr) in self.attributes.iter().enumerate() {
 if i > 0 {
 write!(f, ", ")?;
 }
 write!(f, "{attr}")?;
 }
 write!(f, "]")?;
 }
 Ok(())
 }
}

// ---------------------------------------------------------------------------
// Composite Relation (relation + conditions)
// ---------------------------------------------------------------------------

/// A biological relation decorated with contextual conditions.
///
/// Conditions capture the environmental or experimental context under
/// which the relation holds (e.g., "under hypoxia", "in HeLa cells").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositeRelation {
 /// The core biological relation type.
 pub relation: BioRelation,
 /// Contextual conditions under which this relation holds.
 pub conditions: Vec<Condition>,
}

impl CompositeRelation {
 /// Wrap a [`BioRelation`] in a composite container with no conditions.
 pub fn new(relation: BioRelation) -> Self {
 Self {
 relation,
 conditions: Vec::new(),
 }
 }

 /// Add a condition to this relation.
 pub fn with_condition(mut self, condition: Condition) -> Self {
 self.conditions.push(condition);
 self
 }

 /// Add multiple conditions.
 pub fn with_conditions(mut self, conditions: Vec<Condition>) -> Self {
 self.conditions.extend(conditions);
 self
 }
}

impl fmt::Display for CompositeRelation {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "{}", self.relation)?;
 if !self.conditions.is_empty() {
 write!(f, " [")?;
 for (i, cond) in self.conditions.iter().enumerate() {
 if i > 0 {
 write!(f, ", ")?;
 }
 write!(f, "{cond}")?;
 }
 write!(f, "]")?;
 }
 Ok(())
 }
}

// ---------------------------------------------------------------------------
// Attribute
// ---------------------------------------------------------------------------

/// A key-value attribute attached to an entity in a composite triplet.
///
/// # Examples
///
/// - `Attribute::new("mutation", "L858R")` — EGFR mutation
/// - `Attribute::new("site", "Tyr705")` — phosphorylation site
/// - `Attribute::new("isoform", "alpha")` — protein isoform
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Attribute {
 /// Attribute category (e.g., "mutation", "site", "isoform").
 pub key: String,
 /// Attribute value (e.g., "L858R", "Tyr705", "alpha").
 pub value: String,
}

impl Attribute {
 /// Create a new attribute.
 pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
 Self {
 key: key.into(),
 value: value.into(),
 }
 }

 /// Shortcut for a mutation attribute.
 pub fn mutation(value: impl Into<String>) -> Self {
 Self::new("mutation", value)
 }

 /// Shortcut for a phosphorylation site attribute.
 pub fn site(value: impl Into<String>) -> Self {
 Self::new("site", value)
 }

 /// Shortcut for an isoform attribute.
 pub fn isoform(value: impl Into<String>) -> Self {
 Self::new("isoform", value)
 }

 /// Shortcut for a cell-line attribute.
 pub fn cell_line(value: impl Into<String>) -> Self {
 Self::new("cell_line", value)
 }
}

impl fmt::Display for Attribute {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "{}:{}", self.key, self.value)
 }
}

// ---------------------------------------------------------------------------
// Condition
// ---------------------------------------------------------------------------

/// A contextual condition attached to a relation in a composite triplet.
///
/// # Examples
///
/// - `Condition::environmental("hypoxic conditions")`
/// - `Condition::cell_line("HeLa")`
/// - `Condition::dosage("10μM")`
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Condition {
 /// The category of condition.
 pub condition_type: ConditionType,
 /// The condition value / description.
 pub value: String,
}

impl Condition {
 /// Create a new condition.
 pub fn new(condition_type: ConditionType, value: impl Into<String>) -> Self {
 Self {
 condition_type,
 value: value.into(),
 }
 }

 /// Environmental condition (e.g., "hypoxic conditions", "low pH").
 pub fn environmental(value: impl Into<String>) -> Self {
 Self::new(ConditionType::Environmental, value)
 }

 /// Cell line context (e.g., "HeLa cells", "MCF-7").
 pub fn cell_line(value: impl Into<String>) -> Self {
 Self::new(ConditionType::CellLine, value)
 }

 /// Tissue context (e.g., "liver tissue", "brain cortex").
 pub fn tissue(value: impl Into<String>) -> Self {
 Self::new(ConditionType::Tissue, value)
 }

 /// Temporal condition (e.g., "during mitosis", "after 24h").
 pub fn temporal(value: impl Into<String>) -> Self {
 Self::new(ConditionType::Temporal, value)
 }

 /// Dosage condition (e.g., "at 10μM").
 pub fn dosage(value: impl Into<String>) -> Self {
 Self::new(ConditionType::Dosage, value)
 }

 /// Experimental setup (e.g., "in vitro", "CRISPR knockout").
 pub fn experimental(value: impl Into<String>) -> Self {
 Self::new(ConditionType::Experimental, value)
 }

 /// Custom condition type.
 pub fn custom(custom_type: impl Into<String>, value: impl Into<String>) -> Self {
 Self::new(ConditionType::Custom(custom_type.into()), value)
 }
}

impl fmt::Display for Condition {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "{}:{}", self.condition_type, self.value)
 }
}

// ---------------------------------------------------------------------------
// Condition Type
// ---------------------------------------------------------------------------

/// Classification of contextual conditions on a relation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConditionType {
 /// Environmental conditions (e.g., "hypoxia", "low pH", "heat shock").
 Environmental,
 /// Cell line context (e.g., "HeLa", "MCF-7", "HEK293T").
 CellLine,
 /// Tissue context (e.g., "liver", "brain cortex").
 Tissue,
 /// Temporal context (e.g., "during mitosis", "after 24h treatment").
 Temporal,
 /// Dosage / concentration (e.g., "at 10μM", "high dose").
 Dosage,
 /// Experimental setup (e.g., "in vitro", "in vivo", "CRISPR KO").
 Experimental,
 /// User-defined condition type.
 Custom(String),
}

impl fmt::Display for ConditionType {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 match self {
 ConditionType::Custom(s) => write!(f, "Custom({s})"),
 other => write!(f, "{other:?}"),
 }
 }
}

// ---------------------------------------------------------------------------
// Provenance
// ---------------------------------------------------------------------------

/// Provenance metadata tracking the origin and confidence of a triplet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provenance {
 /// Source identifier (PubMed ID, DOI, etc.).
 pub source: String,
 /// Extraction confidence score (0.0 to 1.0).
 pub confidence: f64,
 /// Extraction method (e.g., "manual", "autobiokg", "nlp", "rule-based").
 pub method: String,
 /// Original text span from which the triplet was extracted.
 pub source_text: Option<String>,
}

impl Provenance {
 /// Create new provenance metadata.
 pub fn new(source: impl Into<String>, confidence: f64, method: impl Into<String>) -> Self {
 Self {
 source: source.into(),
 confidence: confidence.clamp(0.0, 1.0),
 method: method.into(),
 source_text: None,
 }
 }

 /// Attach the original source text.
 pub fn with_source_text(mut self, text: impl Into<String>) -> Self {
 self.source_text = Some(text.into());
 self
 }
}

impl fmt::Display for Provenance {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(
 f,
 "[source={}, confidence={:.2}, method={}]",
 self.source, self.confidence, self.method
 )
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use crate::entity::ProteinData;

 #[test]
 fn test_paper_example_ptpmeg2_stat3() {
 // Reproduce the paper's canonical example:
 // "Under hypoxic conditions, PTPMeg2 dephosphorylates STAT3 at Tyr705"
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
 );

 assert!(triplet.is_context_aware());
 assert!(triplet.has_conditions());
 assert!(triplet.has_attributes());
 assert_eq!(triplet.subject.entity.id(), "PTPMeg2");
 assert_eq!(triplet.object.entity.id(), "STAT3");
 assert_eq!(triplet.object.get_attribute("site"), Some("Tyr705"));
 assert!(triplet.has_condition_type(&ConditionType::Environmental));
 }

 #[test]
 fn test_flat_conversion() {
 let triplet = CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("A"))),
 CompositeRelation::new(BioRelation::BindsTo)
 .with_condition(Condition::cell_line("HeLa")),
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("B"))),
 );

 let (subj, rel, obj) = triplet.to_flat();
 assert_eq!(subj.id(), "A");
 assert_eq!(*rel, BioRelation::BindsTo);
 assert_eq!(obj.id(), "B");
 }

 #[test]
 fn test_serialization_roundtrip() {
 let triplet = CompositeTriplet::new(
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("X"))),
 CompositeRelation::new(BioRelation::Activates),
 CompositeEntity::new(BioEntity::Protein(ProteinData::new("Y"))),
 )
 .with_provenance(Provenance::new("PMID:12345", 0.95, "autobiokg"));

 let json = serde_json::to_string(&triplet).unwrap();
 let deserialized: CompositeTriplet = serde_json::from_str(&json).unwrap();
 assert_eq!(deserialized.subject.entity.id(), "X");
 assert_eq!(deserialized.provenance.unwrap().confidence, 0.95);
 }
}
