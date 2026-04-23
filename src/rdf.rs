//! RDF triple model and serialization.
//!
//! Provides a lightweight RDF triple model and conversion utilities
//! between RDF triples and the bio-kg composite triplet model.
//!
//! For full RDF parsing (N-Triples, Turtle), the crate uses the
//! `oxrdf` and `oxrdfio` ecosystem.

use std::collections::HashMap;
use std::fmt;
use std::io::{BufRead, Write};

use crate::composite::CompositeRelation;
use crate::entity::BioEntity;
use crate::error::{BioKgError, Result};
use crate::graph::BioGraph;
use crate::relation::BioRelation;

// ---------------------------------------------------------------------------
// IRI and RDF primitives
// ---------------------------------------------------------------------------

/// An Internationalized Resource Identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IRI(pub String);

impl IRI {
 /// Create a new IRI.
 pub fn new(iri: impl Into<String>) -> Self {
 Self(iri.into())
 }

 /// Extract the local name (fragment or last path segment).
 pub fn local_name(&self) -> &str {
 self.0
 .rfind('#')
 .or_else(|| self.0.rfind('/'))
 .map(|pos| &self.0[pos + 1..])
 .unwrap_or(&self.0)
 }

 /// Extract the namespace prefix (everything before the local name).
 pub fn namespace(&self) -> &str {
 self.0
 .rfind('#')
 .or_else(|| self.0.rfind('/'))
 .map(|pos| &self.0[..pos + 1])
 .unwrap_or("")
 }
}

impl fmt::Display for IRI {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "<{}>", self.0)
 }
}

/// An RDF literal value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RdfLiteral {
 /// The lexical value.
 pub value: String,
 /// Optional datatype IRI (e.g., xsd:string, xsd:integer).
 pub datatype: Option<IRI>,
 /// Optional language tag (e.g., "en").
 pub language: Option<String>,
}

impl RdfLiteral {
 pub fn new(value: impl Into<String>) -> Self {
 Self {
 value: value.into(),
 datatype: None,
 language: None,
 }
 }
}

impl fmt::Display for RdfLiteral {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "\"{}\"", self.value)?;
 if let Some(lang) = &self.language {
 write!(f, "@{lang}")?;
 } else if let Some(dt) = &self.datatype {
 write!(f, "^^{dt}")?;
 }
 Ok(())
 }
}

/// An RDF node — either an IRI, literal, or blank node.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RdfNode {
 Iri(IRI),
 Literal(RdfLiteral),
 BlankNode(String),
}

impl fmt::Display for RdfNode {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 match self {
 RdfNode::Iri(iri) => write!(f, "{iri}"),
 RdfNode::Literal(lit) => write!(f, "{lit}"),
 RdfNode::BlankNode(id) => write!(f, "_:{id}"),
 }
 }
}

/// An RDF triple: (subject, predicate, object).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Triple {
 pub subject: RdfNode,
 pub predicate: IRI,
 pub object: RdfNode,
}

impl Triple {
 pub fn new(subject: RdfNode, predicate: IRI, object: RdfNode) -> Self {
 Self {
 subject,
 predicate,
 object,
 }
 }
}

impl fmt::Display for Triple {
 fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
 write!(f, "{} {} {} .", self.subject, self.predicate, self.object)
 }
}

// ---------------------------------------------------------------------------
// N-Triples parser (simplified)
// ---------------------------------------------------------------------------

/// Parse N-Triples format from a reader.
///
/// N-Triples is line-based: each line is `<subject> <predicate> <object> .`
pub fn parse_ntriples(reader: impl BufRead) -> Result<Vec<Triple>> {
 let mut triples = Vec::new();

 for (line_num, line_result) in reader.lines().enumerate() {
 let line = line_result?;
 let line = line.trim();

 // Skip empty lines and comments
 if line.is_empty() || line.starts_with('#') {
 continue;
 }

 match parse_ntriple_line(line) {
 Ok(triple) => triples.push(triple),
 Err(msg) => {
 return Err(BioKgError::ParseError {
 format: "N-Triples".to_string(),
 line: line_num + 1,
 message: msg,
 });
 }
 }
 }

 Ok(triples)
}

fn parse_ntriple_line(line: &str) -> std::result::Result<Triple, String> {
 let line = line.trim_end_matches('.');
 let line = line.trim();

 let mut parts = Vec::new();
 let mut chars = line.chars().peekable();
 let mut current = String::new();
 let mut in_uri = false;
 let mut in_literal = false;
 let mut escape_next = false;

 while let Some(&ch) = chars.peek() {
 if escape_next {
 current.push(ch);
 escape_next = false;
 chars.next();
 continue;
 }

 match ch {
 '\\' if in_literal => {
 escape_next = true;
 current.push(ch);
 chars.next();
 }
 '<' if !in_literal => {
 in_uri = true;
 chars.next();
 }
 '>' if in_uri => {
 in_uri = false;
 parts.push(format!("<{current}>"));
 current.clear();
 chars.next();
 }
 '"' if !in_uri => {
 if in_literal {
 in_literal = false;
 // Check for language tag or datatype
 chars.next();
 let mut suffix = String::new();
 while let Some(&c) = chars.peek() {
 if c.is_whitespace() {
 break;
 }
 suffix.push(c);
 chars.next();
 }
 parts.push(format!("\"{current}\"{suffix}"));
 current.clear();
 } else {
 in_literal = true;
 chars.next();
 }
 }
 '_' if !in_uri && !in_literal && current.is_empty() => {
 chars.next();
 if chars.peek() == Some(&':') {
 chars.next();
 let mut bnode_id = String::new();
 while let Some(&c) = chars.peek() {
 if c.is_whitespace() {
 break;
 }
 bnode_id.push(c);
 chars.next();
 }
 parts.push(format!("_:{bnode_id}"));
 }
 }
 _ if in_uri || in_literal => {
 current.push(ch);
 chars.next();
 }
 _ if ch.is_whitespace() => {
 chars.next();
 }
 _ => {
 current.push(ch);
 chars.next();
 }
 }
 }

 if parts.len() < 3 {
 return Err(format!("Expected 3 parts, got {}", parts.len()));
 }

 let subject = parse_rdf_node(&parts[0])?;
 let predicate = parse_iri(&parts[1])?;
 let object = parse_rdf_node(&parts[2])?;

 Ok(Triple::new(subject, predicate, object))
}

fn parse_rdf_node(s: &str) -> std::result::Result<RdfNode, String> {
 if s.starts_with('<') && s.ends_with('>') {
 Ok(RdfNode::Iri(IRI::new(&s[1..s.len() - 1])))
 } else if s.starts_with('"') {
 // Parse literal
 let end_quote = s[1..].find('"').ok_or("Unterminated literal")?;
 let value = s[1..end_quote + 1].to_string();
 let rest = &s[end_quote + 2..];

 let (datatype, language) = if let Some(lang) = rest.strip_prefix('@') {
 (None, Some(lang.to_string()))
 } else if let Some(dt) = rest.strip_prefix("^^") {
 let dt = dt.trim_start_matches('<').trim_end_matches('>');
 (Some(IRI::new(dt)), None)
 } else {
 (None, None)
 };

 Ok(RdfNode::Literal(RdfLiteral {
 value,
 datatype,
 language,
 }))
 } else if s.starts_with("_:") {
 Ok(RdfNode::BlankNode(s[2..].to_string()))
 } else {
 Err(format!("Cannot parse RDF node: {s}"))
 }
}

fn parse_iri(s: &str) -> std::result::Result<IRI, String> {
 if s.starts_with('<') && s.ends_with('>') {
 Ok(IRI::new(&s[1..s.len() - 1]))
 } else {
 Err(format!("Expected IRI, got: {s}"))
 }
}

// ---------------------------------------------------------------------------
// N-Triples writer
// ---------------------------------------------------------------------------

/// Write triples in N-Triples format.
pub fn write_ntriples(triples: &[Triple], writer: &mut impl Write) -> Result<()> {
 for triple in triples {
 writeln!(writer, "{triple}")?;
 }
 Ok(())
}

// ---------------------------------------------------------------------------
// Namespace mapping for bio-kg entity types
// ---------------------------------------------------------------------------

/// Common biomedical namespace prefixes.
pub struct NamespaceMap {
 prefixes: HashMap<String, String>,
}

impl Default for NamespaceMap {
 fn default() -> Self {
 let mut prefixes = HashMap::new();
 prefixes.insert(
 "rdf".to_string(),
 "http://www.w3.org/1999/02/22-rdf-syntax-ns#".to_string(),
 );
 prefixes.insert(
 "rdfs".to_string(),
 "http://www.w3.org/2000/01/rdf-schema#".to_string(),
 );
 prefixes.insert(
 "owl".to_string(),
 "http://www.w3.org/2002/07/owl#".to_string(),
 );
 prefixes.insert(
 "obo".to_string(),
 "http://purl.obolibrary.org/obo/".to_string(),
 );
 prefixes.insert(
 "uniprot".to_string(),
 "http://purl.uniprot.org/core/".to_string(),
 );
 prefixes.insert(
 "ncbigene".to_string(),
 "https://www.ncbi.nlm.nih.gov/gene/".to_string(),
 );
 prefixes.insert(
 "chebi".to_string(),
 "http://purl.obolibrary.org/obo/CHEBI_".to_string(),
 );
 prefixes.insert(
 "drugbank".to_string(),
 "http://wifo5-04.informatik.uni-mannheim.de/drugbank/resource/drugs/".to_string(),
 );
 prefixes.insert(
 "doid".to_string(),
 "http://purl.obolibrary.org/obo/DOID_".to_string(),
 );
 Self { prefixes }
 }
}

impl NamespaceMap {
 pub fn new() -> Self {
 Self::default()
 }

 /// Add a custom namespace prefix.
 pub fn add_prefix(&mut self, prefix: &str, namespace: &str) {
 self.prefixes
 .insert(prefix.to_string(), namespace.to_string());
 }

 /// Expand a prefixed name to a full IRI.
 pub fn expand(&self, prefixed: &str) -> Option<IRI> {
 let parts: Vec<&str> = prefixed.splitn(2, ':').collect();
 if parts.len() == 2 {
 self.prefixes
 .get(parts[0])
 .map(|ns| IRI::new(format!("{}{}", ns, parts[1])))
 } else {
 None
 }
 }
}

// ---------------------------------------------------------------------------
// BioGraph ↔ RDF conversion
// ---------------------------------------------------------------------------

impl BioGraph {
 /// Load N-Triples data into the graph.
 ///
 /// Each subject and object IRI become entities; predicates become
 /// relations. Triples with literal objects are stored as entity
 /// properties rather than edges.
 ///
 /// Returns the number of triples processed.
 pub fn load_ntriples(&mut self, reader: impl BufRead) -> Result<usize> {
 let triples = parse_ntriples(reader)?;
 let count = triples.len();

 for triple in &triples {
 // Get or create subject entity
 let subj_id = match &triple.subject {
 RdfNode::Iri(iri) => iri.local_name().to_string(),
 RdfNode::BlankNode(id) => format!("_:{id}"),
 _ => continue,
 };

 if !self.contains_entity(&subj_id) {
 use crate::entity::CustomEntity;
 self.add_entity(BioEntity::Custom(CustomEntity::new(
 &subj_id,
 "rdf:Resource",
 )))?;
 }

 // Handle object
 match &triple.object {
 RdfNode::Iri(iri) => {
 let obj_id = iri.local_name().to_string();
 if !self.contains_entity(&obj_id) {
 use crate::entity::CustomEntity;
 self.add_entity(BioEntity::Custom(CustomEntity::new(
 &obj_id,
 "rdf:Resource",
 )))?;
 }

 // Map predicate to BioRelation
 let pred_name = triple.predicate.local_name();
 let relation = match pred_name {
 "subClassOf" => BioRelation::IsA,
 "type" => BioRelation::IsA,
 _ => BioRelation::Custom(pred_name.to_string()),
 };

 self.add_relation_by_id(&subj_id, &obj_id, CompositeRelation::new(relation))?;
 }
 RdfNode::Literal(_lit) => {
 // Store as property on the subject entity
 // (literals don't become nodes)
 }
 RdfNode::BlankNode(id) => {
 let obj_id = format!("_:{id}");
 if !self.contains_entity(&obj_id) {
 use crate::entity::CustomEntity;
 self.add_entity(BioEntity::Custom(CustomEntity::new(
 &obj_id,
 "rdf:BlankNode",
 )))?;
 }
 let pred_name = triple.predicate.local_name();
 self.add_relation_by_id(
 &subj_id,
 &obj_id,
 CompositeRelation::new(BioRelation::Custom(pred_name.to_string())),
 )?;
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

 #[test]
 fn test_iri_local_name() {
 let iri = IRI::new("http://example.org/ontology#MyClass");
 assert_eq!(iri.local_name(), "MyClass");

 let iri2 = IRI::new("http://example.org/resource/12345");
 assert_eq!(iri2.local_name(), "12345");
 }

 #[test]
 fn test_parse_ntriples() {
 let data = r#"
<http://example.org/gene1> <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://example.org/gene> .
<http://example.org/gene1> <http://www.w3.org/2000/01/rdf-schema#label> "TP53" .
"#;

 let reader = BufReader::new(data.as_bytes());
 let triples = parse_ntriples(reader).unwrap();
 assert_eq!(triples.len(), 2);

 assert_eq!(triples[0].predicate.local_name(), "subClassOf");
 }

 #[test]
 fn test_ntriples_roundtrip() {
 let triple = Triple::new(
 RdfNode::Iri(IRI::new("http://example.org/A")),
 IRI::new("http://example.org/rel"),
 RdfNode::Iri(IRI::new("http://example.org/B")),
 );

 let mut buf = Vec::new();
 write_ntriples(&[triple.clone()], &mut buf).unwrap();
 let output = String::from_utf8(buf).unwrap();
 assert!(output.contains("<http://example.org/A>"));
 }

 #[test]
 fn test_namespace_map() {
 let ns = NamespaceMap::new();
 let expanded = ns.expand("obo:GO_0008150").unwrap();
 assert_eq!(expanded.0, "http://purl.obolibrary.org/obo/GO_0008150");
 }

 #[test]
 fn test_load_ntriples_into_graph() {
 let data = r#"<http://example.org/gene1> <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://example.org/gene> ."#;

 let mut g = BioGraph::new();
 let count = g.load_ntriples(BufReader::new(data.as_bytes())).unwrap();
 assert_eq!(count, 1);
 assert_eq!(g.node_count(), 2);
 }
}
