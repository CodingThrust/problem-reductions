use super::*;
use crate::rules::test_helpers::{
    all_simple_graphs, assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::topology::Graph;

fn reduce(source: &KClique<SimpleGraph>) -> ReductionKCliqueToDecisionMIS {
    ReduceTo::<DecisionMis>::reduce_to(source).unwrap()
}

#[test]
fn test_kclique_to_decisionmaximumindependentset_closed_loop() {
    let source = KClique::new(
        SimpleGraph::new(5, vec![(0, 1), (0, 2), (1, 2), (1, 3), (2, 3), (3, 4)]),
        3,
    );
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "KClique->DecisionMIS closed loop",
    );
}

#[test]
fn test_kclique_to_decisionmaximumindependentset_exhaustive() {
    let (mut feasible, mut infeasible) = (0, 0);
    for n in 1..=5 {
        for graph in all_simple_graphs(n) {
            for k in 1..=n {
                let source = KClique::new(graph.clone(), k);
                let reduction = reduce(&source);
                assert_parameter_predictions(&source, &reduction);
                if assert_feasibility_equivalence(&source, &reduction) {
                    feasible += 1;
                } else {
                    infeasible += 1;
                }
            }
        }
    }
    assert!(feasible > 1000 && infeasible > 1000);
}

#[test]
fn test_kclique_to_decisionmaximumindependentset_complement_structure() {
    let source = KClique::new(SimpleGraph::new(4, vec![(0, 1), (1, 2), (2, 3)]), 2);
    let target = reduce(&source).target_problem().clone();
    assert_eq!(*target.bound(), 2);
    let graph = target.inner().graph();
    assert_eq!(graph.num_vertices(), 4);
    assert_eq!(graph.num_edges(), 3);
    assert!(graph.has_edge(0, 2) && graph.has_edge(0, 3) && graph.has_edge(1, 3));
}

#[test]
fn test_kclique_to_decisionmaximumindependentset_infeasible() {
    // The 5-cycle is triangle-free.
    let source = KClique::new(
        SimpleGraph::new(5, vec![(0, 1), (1, 2), (2, 3), (3, 4), (0, 4)]),
        3,
    );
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
fn test_kclique_to_decisionmaximumindependentset_rejects_small_set() {
    let source = KClique::new(SimpleGraph::new(3, vec![(0, 1), (1, 2), (0, 2)]), 3);
    let reduction = reduce(&source);
    assert!(
        reduction
            .extract_solution(&vec![true, true, false])
            .is_err()
    );
}

#[test]
fn test_kclique_to_decisionmaximumindependentset_rejects_dependent_set() {
    // {0, 2} is adjacent in the complement of the path 0-1-2.
    let source = KClique::new(SimpleGraph::new(3, vec![(0, 1), (1, 2)]), 2);
    let reduction = reduce(&source);
    assert!(
        reduction
            .extract_solution(&vec![true, false, true])
            .is_err()
    );
}

#[test]
fn test_kclique_to_decisionmaximumindependentset_rejects_wrong_length() {
    let source = KClique::new(SimpleGraph::new(3, vec![(0, 1), (1, 2)]), 2);
    let reduction = reduce(&source);
    assert!(reduction.extract_solution(&vec![true, true]).is_err());
}
