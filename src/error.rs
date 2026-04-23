//! Unified error types for the bio-kg crate.
//!
//! All fallible operations in bio-kg return [`BioKgError`] via the
//! convenience alias [`Result<T>`](crate::Result).

/// Convenience type alias used throughout the crate.
pub type Result<T> = std::result::Result<T, BioKgError>;

/// Top-level error type for all bio-kg operations.
#[derive(Debug, thiserror::Error)]
pub enum BioKgError {
 /// An entity with the given ID was not found in the graph.
 #[error("Entity not found: {0}")]
 EntityNotFound(String),

 /// Attempted to insert an entity whose ID already exists.
 #[error("Duplicate entity ID: {0}")]
 DuplicateEntity(String),

 /// A parse error encountered while reading OBO, RDF, or other formats.
 #[error("Parse error in {format} at line {line}: {message}")]
 ParseError {
 format: String,
 line: usize,
 message: String,
 },

 /// An invalid or malformed RDF element was encountered.
 #[error("Invalid RDF: {0}")]
 RdfError(String),

 /// An error in the query DSL or query execution.
 #[error("Query error: {0}")]
 QueryError(String),

 /// An I/O error from the standard library.
 #[error("IO error: {0}")]
 IoError(#[from] std::io::Error),

 /// A serialization or deserialization error.
 #[error("Serialization error: {0}")]
 SerializationError(String),

 /// An error from the optional persistence backend.
 #[cfg(feature = "persistence")]
 #[error("Persistence error: {0}")]
 PersistenceError(String),

 /// Entity normalization failed.
 #[error("Normalization error: {0}")]
 NormalizationError(String),

 /// Relation alignment failed.
 #[error("Relation alignment error: {0}")]
 AlignmentError(String),
}

impl From<serde_json::Error> for BioKgError {
 fn from(e: serde_json::Error) -> Self {
 BioKgError::SerializationError(e.to_string())
 }
}

#[cfg(feature = "persistence")]
impl From<sled::Error> for BioKgError {
 fn from(e: sled::Error) -> Self {
 BioKgError::PersistenceError(e.to_string())
 }
}
