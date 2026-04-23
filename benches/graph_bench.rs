use criterion::{Criterion, black_box, criterion_group, criterion_main};

use bio_kg::composite::*;
use bio_kg::entity::*;
use bio_kg::graph::BioGraph;
use bio_kg::relation::BioRelation;

fn build_graph(n: usize) -> BioGraph {
    let mut g = BioGraph::with_capacity(n * 2, n);
    for i in 0..n {
        let _ = g.add_composite_triplet(CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Gene(GeneData::new(format!("gene_{i}")))),
            CompositeRelation::new(BioRelation::AssociatedWith),
            CompositeEntity::new(BioEntity::Disease(DiseaseData::new(format!("disease_{i}")))),
        ));
    }
    g
}

fn bench_graph_construction(c: &mut Criterion) {
    c.bench_function("build_graph_1000", |b| {
        b.iter(|| build_graph(black_box(1000)));
    });
}

fn bench_entity_lookup(c: &mut Criterion) {
    let g = build_graph(10_000);
    c.bench_function("entity_lookup_10k", |b| {
        b.iter(|| g.get_entity(black_box("gene_5000")));
    });
}

fn bench_query_by_condition(c: &mut Criterion) {
    let mut g = BioGraph::new();
    for i in 0..1000 {
        let cond = if i % 3 == 0 {
            Condition::environmental("hypoxia")
        } else {
            Condition::cell_line("HeLa")
        };
        let _ = g.add_composite_triplet(CompositeTriplet::new(
            CompositeEntity::new(BioEntity::Protein(ProteinData::new(format!("P{i}")))),
            CompositeRelation::new(BioRelation::Activates).with_condition(cond),
            CompositeEntity::new(BioEntity::Protein(ProteinData::new(format!("Q{i}")))),
        ));
    }

    c.bench_function("query_by_condition_1000", |b| {
        b.iter(|| g.query_by_condition_type(black_box(&ConditionType::Environmental)));
    });
}

criterion_group!(
    benches,
    bench_graph_construction,
    bench_entity_lookup,
    bench_query_by_condition,
);
criterion_main!(benches);
