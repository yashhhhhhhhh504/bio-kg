//! Typed biological relationship types.
//!
//! Relation types are aligned with the AutoBioKG paper's evaluation
//! benchmarks (DDI, ChemProt, BioRED) and common biomedical ontology
//! relations.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Biological relationship types used as edge labels in the knowledge graph.
///
/// # Paper alignment
///
/// Relation types cover the BioKG paper (Zhang et al., 2023) LitCoin
/// 8 relation types, plus additional benchmarks:
///
/// - **LitCoin/BioKG**: `Association`, `Binding`, `Comparison`, `Conversion`,
/// `Cotreatment`, `DrugInteraction`, `PositiveCorrelation`, `NegativeCorrelation`
/// - **DDI** (Drug-Drug Interaction): `Increases`, `Decreases`, `Mechanism`,
/// `Advise`, `Effect`
/// - **ChemProt** (Chemical-Protein): `Inhibitor`, `Substrate`, `Agonist`,
/// `Antagonist`, `Modulator`
/// - **BioRED**: `AssociatedWith`, `CausativeFor`, `BiomarkerFor`
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BioRelation {
 // ── LitCoin / BioKG paper 8 core relations ──────────────────────
 /// General association between entities (LitCoin: "association").
 Association,
 /// Physical binding interaction (LitCoin: "binding").
 Binding,
 /// Comparison between entities (LitCoin: "comparison").
 Comparison,
 /// Biochemical conversion (LitCoin: "conversion").
 Conversion,
 /// Co-treatment with multiple entities (LitCoin: "cotreatment").
 Cotreatment,
 /// Drug-drug interaction (LitCoin: "drug interaction").
 DrugInteraction,
 /// Positive correlation between entities (LitCoin: "positive correlation").
 PositiveCorrelation,
 /// Negative correlation between entities (LitCoin: "negative correlation").
 NegativeCorrelation,

 // ── Protein-Chemical (ChemProt) ──────────────────────────────────
 /// Chemical acts as an inhibitor of the protein.
 Inhibitor,
 /// Chemical is a substrate of the protein.
 Substrate,
 /// Chemical acts as an agonist.
 Agonist,
 /// Chemical acts as an antagonist.
 Antagonist,
 /// Chemical modulates protein activity (direction unspecified).
 Modulator,

 // ── Drug-Drug Interactions (DDI) ─────────────────────────────────
 /// Drug A increases the effect/level of Drug B.
 Increases,
 /// Drug A decreases the effect/level of Drug B.
 Decreases,
 /// Mechanistic interaction between drugs.
 Mechanism,
 /// Advisory interaction (clinical recommendation).
 Advise,
 /// General pharmacological effect.
 Effect,

 // ── Gene/Protein functional relations ────────────────────────────
 /// Gene encodes a protein product.
 Encodes,
 /// Target is regulated by the source entity.
 RegulatedBy,
 /// Phosphorylation event (kinase → substrate).
 Phosphorylates,
 /// Dephosphorylation event (phosphatase → substrate).
 Dephosphorylates,
 /// Activation of the target entity.
 Activates,
 /// Inhibition of the target entity.
 Inhibits,
 /// Physical binding interaction (typed alias for protein-protein).
 BindsTo,
 /// Co-expression relationship.
 CoExpressedWith,
 /// Upstream of in a signalling cascade.
 UpstreamOf,
 /// Downstream of in a signalling cascade.
 DownstreamOf,

 // ── Pathway relations ────────────────────────────────────────────
 /// Entity participates in a pathway.
 ParticipatesIn,
 /// Pathway is a sub-pathway of another.
 SubPathwayOf,

 // ── Disease / Clinical (BioRED) ──────────────────────────────────
 /// General association (e.g., gene associated with disease).
 AssociatedWith,
 /// Causal relationship (variant causative for disease).
 CausativeFor,
 /// Disease is treated by a drug.
 TreatedBy,
 /// Entity serves as a biomarker for a disease.
 BiomarkerFor,
 /// Gene/protein confers risk for a disease.
 RiskFactorFor,

 // ── Ontology relations (OBO / RDF) ───────────────────────────────
 /// Subclass / subsumption (rdfs:subClassOf).
 IsA,
 /// Mereological part (BFO:part_of).
 PartOf,
 /// Inverse of PartOf.
 HasPart,
 /// Derived from another entity.
 DerivedFrom,

 // ── Variant relations ────────────────────────────────────────────
 /// Variant / mutation occurring in a gene.
 MutationIn,
 /// Gain-of-function mutation effect.
 GainOfFunction,
 /// Loss-of-function mutation effect.
 LossOfFunction,

 // ── Causal relations (BioKG paper: direction annotation) ─────────
 /// Causal relation: source causes or leads to target.
 Causes,
 /// Causal relation: source prevents or inhibits target.
 Prevents,

 // ── Open-ended (open IE) ─────────────────────────────────────────
 /// Custom relation string for open information extraction.
 Custom(String),
}

impl BioRelation {
 /// Returns `true` if this is a directional relation (A → B ≠ B → A).
 pub fn is_directed(&self) -> bool {
 !matches!(
 self,
 BioRelation::Association
 | BioRelation::Binding
 | BioRelation::Comparison
 | BioRelation::Cotreatment
 | BioRelation::CoExpressedWith
 | BioRelation::AssociatedWith
 | BioRelation::BindsTo
 )
 }

 /// Returns `true` if this is a causal relation (has direction information).
 ///
 /// The BioKG paper specifically annotated direction information
 /// for causal inference via PSR.
 pub fn is_causal(&self) -> bool {
 matches!(
 self,
 BioRelation::Causes
 | BioRelation::Prevents
 | BioRelation::Activates
 | BioRelation::Inhibits
 | BioRelation::CausativeFor
 | BioRelation::Increases
 | BioRelation::Decreases
 | BioRelation::PositiveCorrelation
 | BioRelation::NegativeCorrelation
 )
 }

 /// Returns `true` if this is one of the LitCoin/BioKG paper's 8 core relation types.
 pub fn is_litcoin_relation(&self) -> bool {
 matches!(
 self,
 BioRelation::Association
 | BioRelation::Binding
 | BioRelation::Comparison
 | BioRelation::Conversion
 | BioRelation::Cotreatment
 | BioRelation::DrugInteraction
 | BioRelation::PositiveCorrelation
 | BioRelation::NegativeCorrelation
 )
 }
}

impl fmt::Display for BioRelation {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 match self {
 BioRelation::Custom(s) => write!(f, "Custom({s})"),
 other => write!(f, "{other:?}"),
 }
 }
}
