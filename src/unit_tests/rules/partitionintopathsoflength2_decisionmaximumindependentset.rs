use super::*;
use crate::rules::test_helpers::{
    all_simple_graphs, assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::topology::Graph;

fn reduce(source: &PartitionIntoPathsOfLength2<SimpleGraph>) -> ReductionPPL2ToDecisionMIS {
    ReduceTo::<DecisionMis>::reduce_to(source).unwrap()
}

fn path6() -> PartitionIntoPathsOfLength2<SimpleGraph> {
    PartitionIntoPathsOfLength2::new(SimpleGraph::new(
        6,
        vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)],
    ))
}

#[test]
fn test_partitionintopathsoflength2_to_decisionmaximumindependentset_closed_loop() {
    let source = path6();
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "PartitionIntoPathsOfLength2->DecisionMIS closed loop",
    );
    assert_eq!(
        reduction
            .extract_solution(&vec![true, false, false, true])
            .unwrap(),
        vec![0, 0, 0, 1, 1, 1]
    );
}

#[test]
fn test_partitionintopathsoflength2_to_decisionmaximumindependentset_exhaustive() {
    let (mut feasible, mut infeasible) = (0, 0);
    // All graphs on 0 and 3 vertices, and every fifth graph on 6 vertices
    // with at most 9 admissible triples.
    let graphs = (0..=3)
        .step_by(3)
        .flat_map(all_simple_graphs)
        .chain(all_simple_graphs(6).step_by(5));
    for graph in graphs {
        let source = PartitionIntoPathsOfLength2::new(graph);
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        if reduction.target_problem().inner().graph().num_vertices() > 9 {
            continue;
        }
        if assert_feasibility_equivalence(&source, &reduction) {
            feasible += 1;
        } else {
            infeasible += 1;
        }
    }
    assert!(feasible > 100 && infeasible > 100);
}

#[test]
fn test_partitionintopathsoflength2_to_decisionmaximumindependentset_structure() {
    // A triangle {0,1,2} plus the path 3-4-5: triangles count as admissible triples.
    let source = PartitionIntoPathsOfLength2::new(SimpleGraph::new(
        6,
        vec![(0, 1), (1, 2), (0, 2), (3, 4), (4, 5)],
    ));
    let reduction = reduce(&source);
    let target = reduction.target_problem();
    assert_eq!(*target.bound(), 2);
    assert_eq!(target.inner().graph().num_vertices(), 2);
    assert_eq!(target.inner().graph().num_edges(), 0);
    assert_eq!(
        reduction.extract_solution(&vec![true, true]).unwrap(),
        vec![0, 0, 0, 1, 1, 1]
    );
}

#[test]
fn test_partitionintopathsoflength2_to_decisionmaximumindependentset_infeasible() {
    // A star K_{1,5}: every admissible triple uses the centre.
    let source =
        PartitionIntoPathsOfLength2::new(SimpleGraph::new(6, (1..6).map(|v| (0, v)).collect()));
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
fn test_partitionintopathsoflength2_to_decisionmaximumindependentset_rejects_overlapping_paths() {
    let reduction = reduce(&path6());
    assert!(
        reduction
            .extract_solution(&vec![true, true, false, false])
            .is_err()
    );
}

#[test]
fn test_partitionintopathsoflength2_to_decisionmaximumindependentset_rejects_partial_cover() {
    let reduction = reduce(&path6());
    assert!(
        reduction
            .extract_solution(&vec![false, true, false, false])
            .is_err()
    );
}

#[test]
fn test_partitionintopathsoflength2_to_decisionmaximumindependentset_rejects_wrong_length() {
    let reduction = reduce(&path6());
    assert!(reduction.extract_solution(&vec![true]).is_err());
}
