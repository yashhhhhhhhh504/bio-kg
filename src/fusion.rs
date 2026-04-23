//! Knowledge fusion module — entity normalization and relation alignment.
//!
//! Implements the AutoBioKG paper's knowledge fusion pipeline (§3):
//!
//! 1. **Entity Normalization**: Maps extracted entity mentions to
//! canonical identifiers (UMLS, UniProt, ChEBI, etc.)
//! 2. **Relation Alignment**: Consolidates semantically similar
//! relation strings into canonical [`BioRelation`] types using
//! dynamic vocabulary expansion.

use std::collections::HashMap;

use crate::entity::EntityType;
use crate::relation::BioRelation;

// ---------------------------------------------------------------------------
// Entity Normalization
// ---------------------------------------------------------------------------

/// Result of normalizing an entity mention to a canonical form.
#[derive(Debug, Clone)]
pub struct NormalizationResult {
 /// Canonical identifier (e.g., "UMLS:C0031213", "UniProt:P04637").
 pub canonical_id: String,
 /// Canonical name (e.g., "TP53", "Aspirin").
 pub canonical_name: String,
 /// Confidence score (0.0–1.0).
 pub confidence: f64,
 /// Source database (e.g., "UMLS", "UniProt", "ChEBI", "DrugBank").
 pub source: String,
}

/// Trait for entity normalization.
///
/// Implementors map free-text entity mentions to canonical identifiers.
/// The AutoBioKG paper uses UMLS + SapBERT for this; we provide a
/// trait-based system so users can plug in their own normalizer.
pub trait EntityNormalizer {
 /// Normalize a text mention to a canonical entity.
 ///
 /// Returns `None` if the mention cannot be normalized.
 fn normalize(
 &self,
 mention: &str,
 entity_type: Option<EntityType>,
 ) -> Option<NormalizationResult>;
}

/// A simple dictionary-based entity normalizer.
///
/// Maps known synonyms/aliases to canonical identifiers. This is a
/// lightweight alternative to UMLS/SapBERT for offline use.
///
/// # Examples
///
/// ```
/// use bio_kg::fusion::{DictionaryNormalizer, EntityNormalizer};
///
/// let mut norm = DictionaryNormalizer::new();
/// norm.add_synonym("p53", "TP53", "UniProt:P04637", "UniProt");
/// norm.add_synonym("tumor protein p53", "TP53", "UniProt:P04637", "UniProt");
///
/// let result = norm.normalize("p53", None).unwrap();
/// assert_eq!(result.canonical_name, "TP53");
/// ```
#[derive(Debug, Clone, Default)]
pub struct DictionaryNormalizer {
 /// Lowercase mention → (canonical_id, canonical_name, source)
 entries: HashMap<String, (String, String, String)>,
}

impl DictionaryNormalizer {
 /// Create an empty normalizer.
 pub fn new() -> Self {
 Self::default()
 }

 /// Add a synonym mapping.
 pub fn add_synonym(
 &mut self,
 mention: &str,
 canonical_name: &str,
 canonical_id: &str,
 source: &str,
 ) {
 self.entries.insert(
 mention.to_lowercase(),
 (
 canonical_id.to_string(),
 canonical_name.to_string(),
 source.to_string(),
 ),
 );
 }

 /// Bulk-load synonym mappings from an iterator.
 pub fn add_synonyms(
 &mut self,
 synonyms: impl IntoIterator<Item = (String, String, String, String)>,
 ) {
 for (mention, name, id, source) in synonyms {
 self.add_synonym(&mention, &name, &id, &source);
 }
 }

 /// Number of synonym entries.
 pub fn len(&self) -> usize {
 self.entries.len()
 }

 /// Whether the normalizer has no entries.
 pub fn is_empty(&self) -> bool {
 self.entries.is_empty()
 }
}

impl EntityNormalizer for DictionaryNormalizer {
 fn normalize(
 &self,
 mention: &str,
 _entity_type: Option<EntityType>,
 ) -> Option<NormalizationResult> {
 let key = mention.to_lowercase();
 self.entries
 .get(&key)
 .map(|(id, name, source)| NormalizationResult {
 canonical_id: id.clone(),
 canonical_name: name.clone(),
 confidence: 1.0, // exact dictionary match
 source: source.clone(),
 })
 }
}

// ---------------------------------------------------------------------------
// Relation Alignment
// ---------------------------------------------------------------------------

/// Result of aligning a relation string to a canonical type.
#[derive(Debug, Clone)]
pub struct AlignedRelation {
 /// The canonical relation type.
 pub relation: BioRelation,
 /// Confidence score (0.0–1.0).
 pub confidence: f64,
 /// Original relation string before alignment.
 pub original: String,
}

/// Trait for relation alignment.
///
/// Implementors map free-text relation strings to canonical
/// [`BioRelation`] types. The AutoBioKG paper uses dynamic vocabulary
/// expansion for this.
pub trait RelationAligner {
 /// Align a relation string to a canonical type.
 ///
 /// Returns `None` if the string cannot be aligned.
 fn align(&self, relation: &str) -> Option<AlignedRelation>;
}

/// A synonym-based relation aligner.
///
/// Maps relation string variants to canonical [`BioRelation`] types.
///
/// # Examples
///
/// ```
/// use bio_kg::fusion::{SynonymAligner, RelationAligner};
/// use bio_kg::relation::BioRelation;
///
/// let mut aligner = SynonymAligner::new();
/// aligner.add_synonym("upregulates", BioRelation::Activates);
/// aligner.add_synonym("enhances", BioRelation::Activates);
/// aligner.add_synonym("suppresses", BioRelation::Inhibits);
///
/// let result = aligner.align("upregulates").unwrap();
/// assert_eq!(result.relation, BioRelation::Activates);
/// ```
#[derive(Debug, Clone, Default)]
pub struct SynonymAligner {
 synonyms: HashMap<String, BioRelation>,
}

impl SynonymAligner {
 /// Create an empty aligner.
 pub fn new() -> Self {
 Self::default()
 }

 /// Create an aligner pre-loaded with common biomedical relation synonyms.
 ///
 /// Includes mappings for the BioKG paper's 8 LitCoin relation types,
 /// plus common biomedical relation synonyms.
 pub fn with_defaults() -> Self {
 let mut aligner = Self::new();

 // ── LitCoin/BioKG paper 8 core relations ────────────────────
 for s in &["association", "associated", "association with"] {
 aligner.add_synonym(s, BioRelation::Association);
 }
 for s in &["binding", "binds", "binds to", "interacts with"] {
 aligner.add_synonym(s, BioRelation::Binding);
 }
 for s in &["comparison", "compared to", "compared with"] {
 aligner.add_synonym(s, BioRelation::Comparison);
 }
 for s in &["conversion", "converts", "converted to", "transformed to"] {
 aligner.add_synonym(s, BioRelation::Conversion);
 }
 for s in &[
 "cotreatment",
 "co-treatment",
 "combined with",
 "in combination with",
 ] {
 aligner.add_synonym(s, BioRelation::Cotreatment);
 }
 for s in &[
 "drug interaction",
 "drug-drug interaction",
 "interacts with drug",
 ] {
 aligner.add_synonym(s, BioRelation::DrugInteraction);
 }
 for s in &[
 "positive correlation",
 "positively correlated",
 "positively correlates",
 ] {
 aligner.add_synonym(s, BioRelation::PositiveCorrelation);
 }
 for s in &[
 "negative correlation",
 "negatively correlated",
 "negatively correlates",
 "inversely correlated",
 ] {
 aligner.add_synonym(s, BioRelation::NegativeCorrelation);
 }

 // ── Activation synonyms ─────────────────────────────────────
 for s in &[
 "activates",
 "upregulates",
 "enhances",
 "stimulates",
 "promotes",
 "induces",
 ] {
 aligner.add_synonym(s, BioRelation::Activates);
 }

 // ── Inhibition synonyms ─────────────────────────────────────
 for s in &[
 "inhibits",
 "downregulates",
 "suppresses",
 "blocks",
 "represses",
 "attenuates",
 ] {
 aligner.add_synonym(s, BioRelation::Inhibits);
 }

 // ── Causal relations (BioKG direction annotation) ───────────
 for s in &["causes", "leads to", "results in"] {
 aligner.add_synonym(s, BioRelation::Causes);
 }
 for s in &["prevents", "protects against"] {
 aligner.add_synonym(s, BioRelation::Prevents);
 }

 // ── Protein interactions ────────────────────────────────────
 for s in &["phosphorylates", "phosphorylation of"] {
 aligner.add_synonym(s, BioRelation::Phosphorylates);
 }
 for s in &["dephosphorylates", "dephosphorylation of"] {
 aligner.add_synonym(s, BioRelation::Dephosphorylates);
 }
 for s in &["encodes", "codes for", "expressed as"] {
 aligner.add_synonym(s, BioRelation::Encodes);
 }

 // ── Legacy association (BioRED) ─────────────────────────────
 for s in &[
 "associated with",
 "linked to",
 "related to",
 "correlated with",
 ] {
 aligner.add_synonym(s, BioRelation::AssociatedWith);
 }

 // ── Treatment ───────────────────────────────────────────────
 for s in &["treats", "treated by", "used for", "therapeutic for"] {
 aligner.add_synonym(s, BioRelation::TreatedBy);
 }

 // ── Ontology ────────────────────────────────────────────────
 for s in &["is a", "is_a", "subclass of", "subtype of"] {
 aligner.add_synonym(s, BioRelation::IsA);
 }
 for s in &["part of", "part_of", "component of", "contained in"] {
 aligner.add_synonym(s, BioRelation::PartOf);
 }

 aligner
 }

 /// Add a synonym mapping.
 pub fn add_synonym(&mut self, synonym: &str, relation: BioRelation) {
 self.synonyms.insert(synonym.to_lowercase(), relation);
 }

 /// Number of synonym entries.
 pub fn len(&self) -> usize {
 self.synonyms.len()
 }

 /// Whether the aligner has no entries.
 pub fn is_empty(&self) -> bool {
 self.synonyms.is_empty()
 }
}

impl RelationAligner for SynonymAligner {
 fn align(&self, relation: &str) -> Option<AlignedRelation> {
 let key = relation.to_lowercase();
 self.synonyms.get(&key).map(|r| AlignedRelation {
 relation: r.clone(),
 confidence: 1.0,
 original: relation.to_string(),
 })
 }
}

// ---------------------------------------------------------------------------
// Knowledge Fusion Pipeline
// ---------------------------------------------------------------------------

/// The complete knowledge fusion pipeline (paper §3).
///
/// Combines entity normalization and relation alignment into a single
/// processing step that transforms raw extracted triplet components
/// into normalized, canonical forms.
pub struct FusionPipeline<N: EntityNormalizer, R: RelationAligner> {
 pub normalizer: N,
 pub aligner: R,
}

impl<N: EntityNormalizer, R: RelationAligner> FusionPipeline<N, R> {
 /// Create a new fusion pipeline.
 pub fn new(normalizer: N, aligner: R) -> Self {
 Self {
 normalizer,
 aligner,
 }
 }

 /// Normalize an entity mention.
 pub fn normalize_entity(
 &self,
 mention: &str,
 entity_type: Option<EntityType>,
 ) -> Option<NormalizationResult> {
 self.normalizer.normalize(mention, entity_type)
 }

 /// Align a relation string.
 pub fn align_relation(&self, relation: &str) -> Option<AlignedRelation> {
 self.aligner.align(relation)
 }
}

/// Convenience constructor for a default pipeline using dictionary-based
/// normalization and synonym-based alignment.
pub fn default_pipeline() -> FusionPipeline<DictionaryNormalizer, SynonymAligner> {
 FusionPipeline::new(DictionaryNormalizer::new(), SynonymAligner::with_defaults())
}

#[cfg(test)]
mod tests {
 use super::*;

 #[test]
 fn test_dictionary_normalizer() {
 let mut norm = DictionaryNormalizer::new();
 norm.add_synonym("p53", "TP53", "UniProt:P04637", "UniProt");
 norm.add_synonym("tumor protein p53", "TP53", "UniProt:P04637", "UniProt");

 let r = norm.normalize("p53", None).unwrap();
 assert_eq!(r.canonical_name, "TP53");
 assert_eq!(r.canonical_id, "UniProt:P04637");

 // Case-insensitive
 let r2 = norm.normalize("P53", None).unwrap();
 assert_eq!(r2.canonical_name, "TP53");

 // Unknown mention
 assert!(norm.normalize("unknown_protein", None).is_none());
 }

 #[test]
 fn test_synonym_aligner() {
 let aligner = SynonymAligner::with_defaults();

 let r = aligner.align("upregulates").unwrap();
 assert_eq!(r.relation, BioRelation::Activates);

 let r2 = aligner.align("suppresses").unwrap();
 assert_eq!(r2.relation, BioRelation::Inhibits);

 assert!(aligner.align("unknown_relation").is_none());
 }

 #[test]
 fn test_fusion_pipeline() {
 let pipeline = default_pipeline();

 let r = pipeline.align_relation("enhances").unwrap();
 assert_eq!(r.relation, BioRelation::Activates);
 }
}
