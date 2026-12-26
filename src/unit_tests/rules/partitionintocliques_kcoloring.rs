use super::*;
use crate::rules::test_helpers::{
    all_simple_graphs, assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;

fn reduce(source: &PartitionIntoCliques<SimpleGraph>) -> ReductionPartitionIntoCliquesToKColoring {
    ReduceTo::<KColoring<KN, SimpleGraph>>::reduce_to(source).unwrap()
}

fn example() -> PartitionIntoCliques<SimpleGraph> {
    PartitionIntoCliques::new(
        SimpleGraph::new(5, vec![(0, 1), (0, 2), (1, 2), (2, 3), (3, 4)]),
        2,
    )
}

#[test]
fn test_partitionintocliques_to_kcoloring_closed_loop() {
    let source = example();
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "PartitionIntoCliques->KColoring closed loop",
    );
}

#[test]
fn test_partitionintocliques_to_kcoloring_exhaustive() {
    let (mut feasible, mut infeasible) = (0, 0);
    // Every graph on 1..=4 vertices with every K, and on 5 vertices with K <= 3.
    let cases = (1..=4)
        .flat_map(|n| all_simple_graphs(n).flat_map(move |g| (1..=n).map(move |k| (g.clone(), k))))
        .chain(all_simple_graphs(5).flat_map(|g| (1..=3).map(move |k| (g.clone(), k))));
    for (graph, k) in cases {
        let source = PartitionIntoCliques::new(graph, k);
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        if assert_feasibility_equivalence(&source, &reduction) {
            feasible += 1;
        } else {
            infeasible += 1;
        }
    }
    assert!(feasible > 1000 && infeasible > 1000);
}

#[test]
fn test_partitionintocliques_to_kcoloring_structure() {
    let reduction = reduce(&example());
    let target = reduction.target_problem();
    assert_eq!(target.num_colors(), 2);
    assert_eq!(target.graph().num_vertices(), 5);
    // Complement of 5 edges on 5 vertices.
    assert_eq!(target.graph().num_edges(), 5);
    assert!(target.graph().has_edge(0, 3) && target.graph().has_edge(2, 4));
    assert!(!target.graph().has_edge(2, 3));
}

#[test]
fn test_partitionintocliques_to_kcoloring_infeasible() {
    // The path 0-1-2-3 is not a single clique.
    let source = PartitionIntoCliques::new(SimpleGraph::new(4, vec![(0, 1), (1, 2), (2, 3)]), 1);
    let reduction = reduce(&source);
    assert!(BruteForce::new().solve(&source).unwrap().is_none());
    assert!(
        BruteForce::new()
            .find_all_witnesses(reduction.target_problem())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn test_partitionintocliques_to_kcoloring_rejects_improper_colouring() {
    let reduction = reduce(&example());
    // Vertices 2 and 4 are non-adjacent in G, so they cannot share a clique.
    assert!(reduction.extract_solution(&vec![0, 0, 0, 0, 0]).is_err());
}

#[test]
fn test_partitionintocliques_to_kcoloring_rejects_out_of_range_colour() {
    let reduction = reduce(&example());
    assert!(reduction.extract_solution(&vec![0, 0, 0, 2, 2]).is_err());
}

#[test]
fn test_partitionintocliques_to_kcoloring_rejects_wrong_length() {
    let reduction = reduce(&example());
    assert!(reduction.extract_solution(&vec![0, 0, 0]).is_err());
}
