//! OBO flat-file format parser.
//!
//! Parses OBO 1.4 format files (Gene Ontology, Human Phenotype
//! Ontology, Disease Ontology, etc.) into [`OboTerm`] structures
//! that can be loaded into a [`BioGraph`](crate::graph::BioGraph).
//!
//! # OBO Format Overview
//!
//! An OBO file consists of a header followed by stanzas:
//! - `[Term]` — defines an ontology term
//! - `[Typedef]` — defines a relationship type
//!
//! Each stanza contains `tag: value` lines.
//!
//! # Examples
//!
//! ```no_run
//! use bio_kg::obo::OboParser;
//! use std::io::BufReader;
//! use std::fs::File;
//!
//! let file = File::open("go-basic.obo").unwrap();
//! let reader = BufReader::new(file);
//! let document = OboParser::parse(reader).unwrap();
//!
//! println!("Parsed {} terms", document.terms.len());
//! ```

use std::io::BufRead;

use crate::composite::CompositeRelation;
use crate::entity::{BioEntity, OntologyTermData};
use crate::error::Result;
use crate::graph::BioGraph;
use crate::relation::BioRelation;

// ---------------------------------------------------------------------------
// OBO data structures
// ---------------------------------------------------------------------------

/// A parsed OBO document.
#[derive(Debug, Clone, Default)]
pub struct OboDocument {
 /// Header metadata (format-version, ontology name, etc.).
 pub header: OboHeader,
 /// Parsed `[Term]` stanzas.
 pub terms: Vec<OboTerm>,
 /// Parsed `[Typedef]` stanzas.
 pub typedefs: Vec<OboTypedef>,
}

/// OBO file header metadata.
#[derive(Debug, Clone, Default)]
pub struct OboHeader {
 pub format_version: Option<String>,
 pub ontology: Option<String>,
 pub default_namespace: Option<String>,
 pub date: Option<String>,
 pub saved_by: Option<String>,
 pub other: Vec<(String, String)>,
}

/// A parsed OBO `[Term]` stanza.
#[derive(Debug, Clone, Default)]
pub struct OboTerm {
 /// Term ID (e.g., "GO:0008150").
 pub id: String,
 /// Term name (e.g., "biological_process").
 pub name: String,
 /// Namespace (e.g., "biological_process", "cellular_component").
 pub namespace: Option<String>,
 /// Definition text.
 pub definition: Option<String>,
 /// Comment.
 pub comment: Option<String>,
 /// Parent term IDs via `is_a` relations.
 pub is_a: Vec<String>,
 /// Other relationships: (relation_type, target_id).
 pub relationships: Vec<(String, String)>,
 /// Synonyms.
 pub synonyms: Vec<OboSynonym>,
 /// Cross-references.
 pub xrefs: Vec<String>,
 /// Alternative IDs.
 pub alt_ids: Vec<String>,
 /// Whether this term is obsolete.
 pub is_obsolete: bool,
 /// Replaced-by term (if obsolete).
 pub replaced_by: Option<String>,
 /// Subset memberships.
 pub subsets: Vec<String>,
}

/// An OBO synonym with scope.
#[derive(Debug, Clone)]
pub struct OboSynonym {
 /// The synonym text.
 pub text: String,
 /// Scope: EXACT, BROAD, NARROW, RELATED.
 pub scope: String,
}

/// A parsed OBO `[Typedef]` stanza.
#[derive(Debug, Clone, Default)]
pub struct OboTypedef {
 pub id: String,
 pub name: String,
 pub is_transitive: bool,
 pub is_symmetric: bool,
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

/// OBO flat-file format parser.
///
/// Streaming parser for OBO 1.4 format. Reads line-by-line and produces
/// an [`OboDocument`] containing all terms and typedefs.
pub struct OboParser;

impl OboParser {
 /// Parse an OBO file from a buffered reader.
 pub fn parse(reader: impl BufRead) -> Result<OboDocument> {
 let mut doc = OboDocument::default();
 let mut current_term: Option<OboTerm> = None;
 let mut current_typedef: Option<OboTypedef> = None;
 let mut in_header = true;
 let mut line_num = 0;

 for line_result in reader.lines() {
 line_num += 1;
 let line = line_result?;
 let line = line.trim();

 // Skip empty lines and comments
 if line.is_empty() {
 continue;
 }

 // Strip inline comments
 let line = if let Some(pos) = line.find(" !") {
 &line[..pos]
 } else {
 line
 };
 let line = line.trim();

 // Stanza headers
 if line == "[Term]" {
 // Flush previous stanza
 if let Some(term) = current_term.take() {
 doc.terms.push(term);
 }
 if let Some(typedef) = current_typedef.take() {
 doc.typedefs.push(typedef);
 }
 current_term = Some(OboTerm::default());
 in_header = false;
 continue;
 }

 if line == "[Typedef]" {
 if let Some(term) = current_term.take() {
 doc.terms.push(term);
 }
 if let Some(typedef) = current_typedef.take() {
 doc.typedefs.push(typedef);
 }
 current_typedef = Some(OboTypedef::default());
 in_header = false;
 continue;
 }

 // Skip unknown stanza types
 if line.starts_with('[') && line.ends_with(']') {
 if let Some(term) = current_term.take() {
 doc.terms.push(term);
 }
 if let Some(typedef) = current_typedef.take() {
 doc.typedefs.push(typedef);
 }
 continue;
 }

 // Parse tag: value
 let Some(colon_pos) = line.find(':') else {
 continue;
 };
 let tag = line[..colon_pos].trim();
 let value = line[colon_pos + 1..].trim();

 if in_header {
 match tag {
 "format-version" => doc.header.format_version = Some(value.to_string()),
 "ontology" => doc.header.ontology = Some(value.to_string()),
 "default-namespace" => doc.header.default_namespace = Some(value.to_string()),
 "date" => doc.header.date = Some(value.to_string()),
 "saved-by" => doc.header.saved_by = Some(value.to_string()),
 _ => doc.header.other.push((tag.to_string(), value.to_string())),
 }
 } else if let Some(ref mut term) = current_term {
 Self::parse_term_tag(term, tag, value, line_num)?;
 } else if let Some(ref mut typedef) = current_typedef {
 Self::parse_typedef_tag(typedef, tag, value);
 }
 }

 // Flush final stanza
 if let Some(term) = current_term {
 doc.terms.push(term);
 }
 if let Some(typedef) = current_typedef {
 doc.typedefs.push(typedef);
 }

 Ok(doc)
 }

 fn parse_term_tag(term: &mut OboTerm, tag: &str, value: &str, _line: usize) -> Result<()> {
 match tag {
 "id" => term.id = value.to_string(),
 "name" => term.name = value.to_string(),
 "namespace" => term.namespace = Some(value.to_string()),
 "def" => {
 // Parse def: "definition text" [xrefs]
 if let Some(end_quote) = value[1..].find('"') {
 term.definition = Some(value[1..end_quote + 1].to_string());
 }
 }
 "comment" => term.comment = Some(value.to_string()),
 "is_a" => {
 // is_a: GO:0003674
 let parent_id = value.split_whitespace().next().unwrap_or(value);
 term.is_a.push(parent_id.to_string());
 }
 "relationship" => {
 // relationship: part_of GO:0043226
 let parts: Vec<&str> = value.splitn(2, ' ').collect();
 if parts.len() == 2 {
 let target = parts[1].split_whitespace().next().unwrap_or(parts[1]);
 term.relationships
 .push((parts[0].to_string(), target.to_string()));
 }
 }
 "synonym" => {
 // synonym: "text" SCOPE [xref]
 if let Some(end_quote) = value[1..].find('"') {
 let text = value[1..end_quote + 1].to_string();
 let rest = &value[end_quote + 2..].trim();
 let scope = rest.split_whitespace().next().unwrap_or("RELATED");
 term.synonyms.push(OboSynonym {
 text,
 scope: scope.to_string(),
 });
 }
 }
 "xref" => term.xrefs.push(value.to_string()),
 "alt_id" => term.alt_ids.push(value.to_string()),
 "is_obsolete" => term.is_obsolete = value == "true",
 "replaced_by" => term.replaced_by = Some(value.to_string()),
 "subset" => term.subsets.push(value.to_string()),
 _ => {} // Ignore unknown tags
 }
 Ok(())
 }

 fn parse_typedef_tag(typedef: &mut OboTypedef, tag: &str, value: &str) {
 match tag {
 "id" => typedef.id = value.to_string(),
 "name" => typedef.name = value.to_string(),
 "is_transitive" => typedef.is_transitive = value == "true",
 "is_symmetric" => typedef.is_symmetric = value == "true",
 _ => {}
 }
 }
}

// ---------------------------------------------------------------------------
// BioGraph integration
// ---------------------------------------------------------------------------

impl BioGraph {
 /// Load an OBO ontology file into the graph.
 ///
 /// Each `[Term]` becomes an `OntologyTerm` node. `is_a` and
 /// `relationship` entries become edges.
 ///
 /// Returns the number of terms loaded.
 pub fn load_obo(&mut self, reader: impl BufRead) -> Result<usize> {
 let doc = OboParser::parse(reader)?;
 let mut count = 0;

 // First pass: add all terms as nodes
 for term in &doc.terms {
 if term.is_obsolete {
 continue;
 }
 let entity = BioEntity::OntologyTerm(OntologyTermData {
 id: term.id.clone(),
 name: term.name.clone(),
 namespace: term.namespace.clone(),
 definition: term.definition.clone(),
 is_obsolete: false,
 xrefs: term.xrefs.clone(),
 properties: Default::default(),
 });

 // Skip if already exists (e.g., from a previous load)
 if !self.contains_entity(&term.id) {
 self.add_entity(entity)?;
 count += 1;
 }
 }

 // Second pass: add edges
 for term in &doc.terms {
 if term.is_obsolete {
 continue;
 }

 // is_a edges
 for parent_id in &term.is_a {
 if self.contains_entity(parent_id) {
 self.add_relation_by_id(
 &term.id,
 parent_id,
 CompositeRelation::new(BioRelation::IsA),
 )?;
 }
 }

 // Other relationships
 for (rel_type, target_id) in &term.relationships {
 if self.contains_entity(target_id) {
 let relation = match rel_type.as_str() {
 "part_of" => BioRelation::PartOf,
 "has_part" => BioRelation::HasPart,
 "derives_from" | "derived_from" => BioRelation::DerivedFrom,
 "regulates" => BioRelation::RegulatedBy,
 other => BioRelation::Custom(other.to_string()),
 };
 self.add_relation_by_id(&term.id, target_id, CompositeRelation::new(relation))?;
 }
 }
 }

 Ok(count)
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use std::io::BufReader;

 const SAMPLE_OBO: &str = r#"format-version: 1.4
ontology: test

[Term]
id: GO:0008150
name: biological_process
namespace: biological_process
def: "A biological process represents a specific objective." [GOC:go_curators]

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
id: GO:0043226
name: organelle
namespace: cellular_component

[Term]
id: GO:0005634
name: nucleus
namespace: cellular_component
is_a: GO:0043226
relationship: part_of GO:0043226

[Typedef]
id: part_of
name: part of
is_transitive: true
"#;

 #[test]
 fn test_parse_obo() {
 let reader = BufReader::new(SAMPLE_OBO.as_bytes());
 let doc = OboParser::parse(reader).unwrap();

 assert_eq!(doc.header.format_version.as_deref(), Some("1.4"));
 assert_eq!(doc.header.ontology.as_deref(), Some("test"));
 assert_eq!(doc.terms.len(), 5);

 let apoptosis = &doc.terms[2];
 assert_eq!(apoptosis.id, "GO:0006915");
 assert_eq!(apoptosis.name, "apoptotic process");
 assert_eq!(apoptosis.is_a, vec!["GO:0009987"]);
 assert_eq!(apoptosis.synonyms.len(), 2);
 assert_eq!(apoptosis.synonyms[0].text, "apoptosis");
 assert_eq!(apoptosis.synonyms[0].scope, "EXACT");

 let nucleus = &doc.terms[4];
 assert_eq!(nucleus.relationships.len(), 1);
 assert_eq!(nucleus.relationships[0].0, "part_of");
 assert_eq!(nucleus.relationships[0].1, "GO:0043226");

 assert_eq!(doc.typedefs.len(), 1);
 assert!(doc.typedefs[0].is_transitive);
 }

 #[test]
 fn test_load_obo_into_graph() {
 let mut g = BioGraph::new();
 let reader = BufReader::new(SAMPLE_OBO.as_bytes());
 let count = g.load_obo(reader).unwrap();

 assert_eq!(count, 5);
 assert_eq!(g.node_count(), 5);

 // Check ontology hierarchy
 assert!(g.contains_entity("GO:0008150"));
 assert!(g.contains_entity("GO:0006915"));

 // Ancestors of apoptotic process → cellular process → biological_process
 let ancestors = g.ancestors("GO:0006915");
 assert!(!ancestors.is_empty());
 }
}
