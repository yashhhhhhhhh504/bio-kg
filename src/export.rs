//! Graph visualization via DOT (Graphviz) export.
//!
//! Generates DOT format output that can be rendered with Graphviz
//! (`dot`, `neato`, `fdp`) or viewed in online tools like
//! <https://dreampuf.github.io/GraphvizOnline/>.
//!
//! # Examples
//!
//! ```no_run
//! use bio_kg::prelude::*;
//! use bio_kg::export::DotExporter;
//! use std::fs;
//!
//! let mut graph = BioGraph::new();
//! // ... populate graph ...
//!
//! let exporter = DotExporter::new(&graph);
//! let dot = exporter.to_dot();
//! fs::write("graph.dot", &dot).unwrap();
//!
//! // Then render: dot -Tpng graph.dot -o graph.png
//! // Or:         dot -Tsvg graph.dot -o graph.svg
//! ```

use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::io::Write;

use crate::entity::EntityType;
use crate::graph::BioGraph;

/// Color palette for entity types in DOT output.
fn entity_color(et: EntityType) -> &'static str {
    match et {
        EntityType::Gene => "#4A90D9",
        EntityType::Protein => "#7B68EE",
        EntityType::Chemical => "#F5A623",
        EntityType::Drug => "#D0021B",
        EntityType::Disease => "#E74C3C",
        EntityType::Pathway => "#2ECC71",
        EntityType::Variant => "#9B59B6",
        EntityType::CellType => "#1ABC9C",
        EntityType::Organism => "#8B4513",
        EntityType::OntologyTerm => "#95A5A6",
        EntityType::Custom => "#BDC3C7",
    }
}

/// Shape for entity types in DOT output.
fn entity_shape(et: EntityType) -> &'static str {
    match et {
        EntityType::Gene => "box",
        EntityType::Protein => "ellipse",
        EntityType::Chemical => "diamond",
        EntityType::Drug => "hexagon",
        EntityType::Disease => "octagon",
        EntityType::Pathway => "parallelogram",
        EntityType::Variant => "pentagon",
        EntityType::CellType => "house",
        EntityType::Organism => "triangle",
        EntityType::OntologyTerm => "ellipse",
        EntityType::Custom => "rectangle",
    }
}

/// DOT (Graphviz) exporter for BioGraph.
///
/// Produces DOT format strings that can be rendered to PNG, SVG, or PDF
/// using the Graphviz suite.
pub struct DotExporter<'a> {
    graph: &'a BioGraph,
    /// Graph title.
    title: String,
    /// Whether to include condition labels on edges.
    show_conditions: bool,
    /// Whether to include a legend.
    show_legend: bool,
    /// Maximum label length before truncation.
    max_label_len: usize,
    /// Limit the number of nodes rendered (0 = no limit).
    node_limit: usize,
}

impl<'a> DotExporter<'a> {
    /// Create a new exporter for the given graph.
    pub fn new(graph: &'a BioGraph) -> Self {
        Self {
            graph,
            title: "BioKG".to_string(),
            show_conditions: true,
            show_legend: true,
            max_label_len: 40,
            node_limit: 0,
        }
    }

    /// Set the graph title.
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Whether to show condition annotations on edges.
    pub fn with_conditions(mut self, show: bool) -> Self {
        self.show_conditions = show;
        self
    }

    /// Whether to include a legend showing entity type colors.
    pub fn with_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Set maximum label length before truncation.
    pub fn with_max_label_len(mut self, len: usize) -> Self {
        self.max_label_len = len;
        self
    }

    /// Limit the number of nodes rendered (useful for large graphs).
    /// Set to 0 for no limit.
    pub fn with_node_limit(mut self, limit: usize) -> Self {
        self.node_limit = limit;
        self
    }

    /// Generate a DOT format string.
    pub fn to_dot(&self) -> String {
        let mut dot = String::new();

        // Header
        writeln!(dot, "digraph {} {{", escape_dot_id(&self.title)).unwrap();
        writeln!(dot, "  rankdir=LR;").unwrap();
        writeln!(dot, "  bgcolor=\"#FAFAFA\";").unwrap();
        writeln!(dot, "  node [style=filled, fontname=\"Helvetica\", fontsize=10];").unwrap();
        writeln!(dot, "  edge [fontname=\"Helvetica\", fontsize=8];").unwrap();
        writeln!(
            dot,
            "  label=\"{}\";",
            escape_dot_label(&self.title)
        )
        .unwrap();
        writeln!(dot, "  labelloc=t;").unwrap();
        writeln!(dot, "  fontsize=14;").unwrap();
        writeln!(dot).unwrap();

        // Collect entity IDs (with optional limit)
        let entity_ids = self.graph.entity_ids();
        let ids_to_render: Vec<&str> = if self.node_limit > 0 && entity_ids.len() > self.node_limit
        {
            entity_ids.into_iter().take(self.node_limit).collect()
        } else {
            entity_ids
        };

        // Node ID mapping for DOT (entity ID -> safe DOT node name)
        let mut node_map: HashMap<String, String> = HashMap::new();
        for (i, id) in ids_to_render.iter().enumerate() {
            node_map.insert(id.to_string(), format!("n{i}"));
        }

        // Nodes
        writeln!(dot, "  // Nodes").unwrap();
        for id in &ids_to_render {
            if let Some(entity) = self.graph.get_entity(id) {
                let et = entity.entity.entity_type();
                let color = entity_color(et);
                let shape = entity_shape(et);
                let label = self.make_node_label(id, &entity.entity);
                let dot_id = &node_map[*id];

                writeln!(
                    dot,
                    "  {dot_id} [label=\"{label}\", shape={shape}, fillcolor=\"{color}\", fontcolor=\"white\"];",
                )
                .unwrap();
            }
        }
        writeln!(dot).unwrap();

        // Edges (from triplets)
        writeln!(dot, "  // Edges").unwrap();
        for triplet in self.graph.triplets() {
            let subj_id = triplet.subject.entity.id();
            let obj_id = triplet.object.entity.id();

            if let (Some(from), Some(to)) = (node_map.get(subj_id), node_map.get(obj_id)) {
                let mut label = format!("{}", triplet.relation.relation);

                if self.show_conditions && !triplet.relation.conditions.is_empty() {
                    let conds: Vec<String> = triplet
                        .relation
                        .conditions
                        .iter()
                        .map(|c| format!("{}:{}", c.condition_type, c.value))
                        .collect();
                    label = format!("{} [{}]", label, conds.join(", "));
                }

                let label = truncate_str(&label, self.max_label_len);
                let edge_color = if triplet.relation.relation.is_causal() {
                    "#E74C3C"
                } else {
                    "#333333"
                };

                let style = if triplet.relation.relation.is_directed() {
                    "solid"
                } else {
                    "dashed"
                };

                writeln!(
                    dot,
                    "  {from} -> {to} [label=\"{}\", color=\"{edge_color}\", style={style}];",
                    escape_dot_label(&label)
                )
                .unwrap();
            }
        }

        // Also render edges from the graph engine (non-triplet edges like OBO is_a)
        // These are captured via neighbor traversal of rendered nodes
        for id in &ids_to_render {
            let neighbors = self.graph.neighbors(id, None);
            for (neighbor, rel) in neighbors {
                let neighbor_id = neighbor.entity.id();
                if let (Some(from), Some(to)) = (node_map.get(*id), node_map.get(neighbor_id)) {
                    let label = format!("{}", rel.relation);
                    // Skip if this edge is already from triplets
                    let already_from_triplets = self.graph.triplets().iter().any(|t| {
                        t.subject.entity.id() == *id && t.object.entity.id() == neighbor_id
                    });
                    if !already_from_triplets {
                        writeln!(
                            dot,
                            "  {from} -> {to} [label=\"{}\", color=\"#999999\", style=dotted];",
                            escape_dot_label(&label)
                        )
                        .unwrap();
                    }
                }
            }
        }

        // Legend
        if self.show_legend {
            writeln!(dot).unwrap();
            self.write_legend(&mut dot);
        }

        writeln!(dot, "}}").unwrap();
        dot
    }

    /// Write the DOT string to a file.
    pub fn write_to_file(&self, path: &str) -> std::io::Result<()> {
        let dot = self.to_dot();
        let mut file = std::fs::File::create(path)?;
        file.write_all(dot.as_bytes())?;
        Ok(())
    }

    fn make_node_label(&self, id: &str, entity: &crate::entity::BioEntity) -> String {
        let name = match entity {
            crate::entity::BioEntity::Gene(g) => {
                g.symbol.as_deref().unwrap_or(&g.id).to_string()
            }
            crate::entity::BioEntity::Protein(p) => {
                p.name.as_deref().unwrap_or(&p.id).to_string()
            }
            crate::entity::BioEntity::Disease(d) => {
                d.name.as_deref().unwrap_or(&d.id).to_string()
            }
            crate::entity::BioEntity::Drug(d) => {
                d.name.as_deref().unwrap_or(&d.id).to_string()
            }
            crate::entity::BioEntity::OntologyTerm(o) => o.name.clone(),
            _ => id.to_string(),
        };

        let et = entity.entity_type();
        let type_label = format!("{et}");
        let full = format!("{name}\\n[{type_label}]");
        truncate_str(&full, self.max_label_len * 2).to_string()
    }

    fn write_legend(&self, dot: &mut String) {
        writeln!(dot, "  // Legend").unwrap();
        writeln!(dot, "  subgraph cluster_legend {{").unwrap();
        writeln!(dot, "    label=\"Entity Types\";").unwrap();
        writeln!(dot, "    style=dashed;").unwrap();
        writeln!(dot, "    color=\"#CCCCCC\";").unwrap();
        writeln!(dot, "    fontsize=10;").unwrap();

        let types = [
            EntityType::Gene,
            EntityType::Protein,
            EntityType::Drug,
            EntityType::Disease,
            EntityType::Chemical,
            EntityType::Pathway,
            EntityType::Variant,
            EntityType::OntologyTerm,
        ];

        for (i, et) in types.iter().enumerate() {
            let color = entity_color(*et);
            let shape = entity_shape(*et);
            let label = format!("{et}");
            writeln!(
                dot,
                "    legend_{i} [label=\"{label}\", shape={shape}, fillcolor=\"{color}\", fontcolor=\"white\", width=1.2];",
            )
            .unwrap();
        }

        writeln!(dot, "  }}").unwrap();
    }
}

/// Generate a DOT diagram for a BioGraph's triplets.
///
/// Convenience function for quick exports.
pub fn to_dot(graph: &BioGraph) -> String {
    DotExporter::new(graph).to_dot()
}

/// Generate a DOT diagram and write to a file.
///
/// Convenience function for quick exports.
pub fn write_dot(graph: &BioGraph, path: &str) -> std::io::Result<()> {
    DotExporter::new(graph).write_to_file(path)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn escape_dot_id(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if cleaned.is_empty() {
        "graph".to_string()
    } else {
        cleaned
    }
}

fn escape_dot_label(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composite::*;
    use crate::entity::*;
    use crate::relation::BioRelation;

    #[test]
    fn test_dot_export_basic() {
        let mut g = BioGraph::new();
        g.add_composite_triplet(CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Gene(GeneData::new("TP53").with_symbol("TP53"))),
            CompositeRelation::new(BioRelation::AssociatedWith),
            CompositeEntity::new(BioEntity::Disease(
                DiseaseData::new("DOID:1612").with_name("Breast cancer"),
            )),
        ))
        .unwrap();

        let dot = DotExporter::new(&g).to_dot();
        assert!(dot.contains("digraph"));
        assert!(dot.contains("TP53"));
        assert!(dot.contains("Breast cancer"));
        assert!(dot.contains("AssociatedWith"));
    }

    #[test]
    fn test_dot_export_with_conditions() {
        let mut g = BioGraph::new();
        g.add_composite_triplet(CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Protein(ProteinData::new("PTPMeg2"))),
            CompositeRelation::new(BioRelation::Dephosphorylates)
                .with_condition(Condition::environmental("hypoxia")),
            CompositeEntity::new(BioEntity::Protein(ProteinData::new("STAT3"))),
        ))
        .unwrap();

        let dot = DotExporter::new(&g).with_conditions(true).to_dot();
        assert!(dot.contains("hypoxia"));
    }

    #[test]
    fn test_dot_no_legend() {
        let g = BioGraph::new();
        let dot = DotExporter::new(&g).with_legend(false).to_dot();
        assert!(!dot.contains("cluster_legend"));
    }
}
