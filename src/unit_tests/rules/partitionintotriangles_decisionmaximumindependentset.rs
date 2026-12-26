use super::*;
use crate::rules::test_helpers::{
    all_simple_graphs, assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::topology::Graph;

fn reduce(source: &PartitionIntoTriangles<SimpleGraph>) -> ReductionPITToDecisionMIS {
    ReduceTo::<DecisionMis>::reduce_to(source).unwrap()
}

fn example() -> PartitionIntoTriangles<SimpleGraph> {
    PartitionIntoTriangles::new(SimpleGraph::new(
        6,
        vec![
            (0, 1),
            (0, 2),
            (1, 2),
            (1, 3),
            (2, 3),
            (3, 4),
            (3, 5),
            (4, 5),
        ],
    ))
}

#[test]
fn test_partitionintotriangles_to_decisionmaximumindependentset_closed_loop() {
    let source = example();
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "PartitionIntoTriangles->DecisionMIS closed loop",
    );
    assert_eq!(
        reduction
            .extract_solution(&vec![true, false, true])
            .unwrap(),
        vec![0, 0, 0, 1, 1, 1]
    );
}

#[test]
fn test_partitionintotriangles_to_decisionmaximumindependentset_exhaustive() {
    let (mut feasible, mut infeasible) = (0, 0);
    // All graphs on 0 and 3 vertices, and every third graph on 6 vertices
    // with at most 8 triangles.
    let graphs = (0..=3)
        .step_by(3)
        .flat_map(all_simple_graphs)
        .chain(all_simple_graphs(6).step_by(3));
    for graph in graphs {
        let source = PartitionIntoTriangles::new(graph);
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        if reduction.target_problem().inner().graph().num_vertices() > 8 {
            continue;
        }
        if assert_feasibility_equivalence(&source, &reduction) {
            feasible += 1;
        } else {
            infeasible += 1;
        }
    }
    assert!(feasible > 100 && infeasible > 1000);
}

#[test]
fn test_partitionintotriangles_to_decisionmaximumindependentset_structure() {
    let reduction = reduce(&example());
    let target = reduction.target_problem();
    assert_eq!(*target.bound(), 2);
    let graph = target.inner().graph();
    // Triangles {0,1,2}, {1,2,3}, {3,4,5}: the middle one meets both others.
    assert_eq!(graph.num_vertices(), 3);
    assert_eq!(graph.edges(), vec![(0, 1), (1, 2)]);
}

#[test]
fn test_partitionintotriangles_to_decisionmaximumindependentset_infeasible() {
    // Two triangles sharing vertex 2 plus a pendant path cannot be split.
    let source = PartitionIntoTriangles::new(SimpleGraph::new(
        6,
        vec![(0, 1), (0, 2), (1, 2), (2, 3), (2, 4), (3, 4), (4, 5)],
    ));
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
fn test_partitionintotriangles_to_decisionmaximumindependentset_rejects_overlapping_triangles() {
    let reduction = reduce(&example());
    assert!(
        reduction
            .extract_solution(&vec![true, true, false])
            .is_err()
    );
}

#[test]
fn test_partitionintotriangles_to_decisionmaximumindependentset_rejects_partial_cover() {
    let reduction = reduce(&example());
    assert!(
        reduction
            .extract_solution(&vec![false, false, true])
            .is_err()
    );
}

#[test]
fn test_partitionintotriangles_to_decisionmaximumindependentset_rejects_wrong_length() {
    let reduction = reduce(&example());
    assert!(reduction.extract_solution(&vec![true, true]).is_err());
}
