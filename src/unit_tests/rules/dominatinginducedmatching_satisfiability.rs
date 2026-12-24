use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

/// Every graph on `n` vertices.
fn all_graphs(n: usize) -> impl Iterator<Item = SimpleGraph> {
    let pairs: Vec<_> = (0..n).flat_map(|v| (0..v).map(move |u| (u, v))).collect();
    (0..1usize << pairs.len()).map(move |mask| {
        let edges = (0..pairs.len())
            .filter(|i| (mask >> i) & 1 == 1)
            .map(|i| pairs[i])
            .collect();
        SimpleGraph::new(n, edges)
    })
}

fn reduce(
    source: &DominatingInducedMatching<SimpleGraph>,
) -> ReductionDominatingInducedMatchingToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &DominatingInducedMatching<SimpleGraph>) {
    let reduction = reduce(source);
    let target = reduction.target_problem();
    assert_parameter_predictions(source, &reduction);

    let n = target.num_vars();
    let mut extracted = BTreeSet::new();
    for mask in 0..1usize << n {
        let assignment: Vec<bool> = (0..n).map(|i| (mask >> i) & 1 == 1).collect();
        let satisfied = target.evaluate(&assignment).unwrap().0;
        let solution = reduction.extract_solution(&assignment);
        assert_eq!(solution.is_ok(), satisfied, "{assignment:?}");
        extracted.extend(solution);
    }
    let solutions = BruteForce::new().find_all_witnesses(source).unwrap();
    assert_eq!(extracted, solutions.into_iter().collect());
}

fn target_literals(source: &DominatingInducedMatching<SimpleGraph>) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &DominatingInducedMatching<SimpleGraph>) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &DominatingInducedMatching<SimpleGraph>, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("induced-matching clauses"));
}

#[test]
fn test_dominatinginducedmatching_to_satisfiability_closed_loop() {
    let source = DominatingInducedMatching::new(SimpleGraph::path(5));
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "DominatingInducedMatching->SAT closed loop",
    );
}

#[test]
fn test_dominatinginducedmatching_to_satisfiability_structure() {
    // Edges 1, 2; vertices 3, 4, 5 and the isolated vertex 6; counter variable 7.
    let source = DominatingInducedMatching::new(SimpleGraph::new(4, vec![(0, 1), (1, 2)]));
    assert_eq!(
        target_literals(&source),
        vec![
            vec![-1, 3],
            vec![-3, 1],
            vec![-1, 4],
            vec![-2, 4],
            vec![-4, 1, 2],
            vec![-1, 7],
            vec![-2, -7],
            vec![-2, 5],
            vec![-5, 2],
            vec![-6],
            vec![3, 4],
            vec![-3, -4, 1],
            vec![4, 5],
            vec![-4, -5, 2],
        ]
    );
}

#[test]
fn test_dominatinginducedmatching_to_satisfiability_all_small_graphs() {
    for graph in (0..=4).flat_map(all_graphs) {
        // At most 13 target variables, so every assignment is checked.
        if graph.num_edges() <= 4 {
            assert_equivalent_on_all_assignments(&DominatingInducedMatching::new(graph));
        }
    }
}

#[test]
fn test_dominatinginducedmatching_to_satisfiability_infeasible() {
    assert_infeasible(&DominatingInducedMatching::new(SimpleGraph::cycle(4)));
    assert_infeasible(&DominatingInducedMatching::new(SimpleGraph::cycle(5)));
}

#[test]
fn test_dominatinginducedmatching_to_satisfiability_rejects_invalid_assignments() {
    // The only edge is not selected, so neither endpoint is matched.
    let source = DominatingInducedMatching::new(SimpleGraph::path(2));
    assert_rejects(&source, vec![false, false, false]);
}
