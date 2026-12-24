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

fn reduce(source: &ThreeEdgeColoring<SimpleGraph>) -> ReductionThreeEdgeColoringTo3SAT {
    ReduceTo::<KSatisfiability<K3>>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &ThreeEdgeColoring<SimpleGraph>) {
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

fn target_literals(source: &ThreeEdgeColoring<SimpleGraph>) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &ThreeEdgeColoring<SimpleGraph>) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &ThreeEdgeColoring<SimpleGraph>, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("edge-coloring clauses"));
}

#[test]
fn test_threeedgecoloring_to_ksatisfiability_closed_loop() {
    let source = ThreeEdgeColoring::new(SimpleGraph::complete(4));
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "ThreeEdgeColoring->3-SAT closed loop",
    );
}

#[test]
fn test_threeedgecoloring_to_ksatisfiability_structure() {
    let source = ThreeEdgeColoring::new(SimpleGraph::new(4, vec![(2, 1), (0, 1)]));
    let edges = source.graph().edges();
    assert_eq!(edges.len(), 2);
    assert_eq!(
        target_literals(&source),
        vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
            vec![-1, -4, -4],
            vec![-2, -5, -5],
            vec![-3, -6, -6],
        ]
    );
}

#[test]
fn test_threeedgecoloring_to_ksatisfiability_all_small_graphs() {
    for graph in (0..=4).flat_map(all_graphs) {
        // At most 12 target variables, so every assignment is checked.
        if graph.num_edges() <= 4 {
            assert_equivalent_on_all_assignments(&ThreeEdgeColoring::new(graph));
        }
    }
}

#[test]
fn test_threeedgecoloring_to_ksatisfiability_uses_the_smallest_allowed_color() {
    let reduction = reduce(&ThreeEdgeColoring::new(SimpleGraph::path(3)));
    let assignment = vec![false, true, true, true, false, false];
    assert_eq!(reduction.extract_solution(&assignment).unwrap(), [1, 0]);
}

#[test]
fn test_threeedgecoloring_to_ksatisfiability_high_degree() {
    // Four edges at one vertex give the smallest possible contradiction.
    let source = ThreeEdgeColoring::new(SimpleGraph::star(5));
    assert_eq!(target_literals(&source), vec![vec![1; 3], vec![-1; 3]]);
    assert_equivalent_on_all_assignments(&source);
    assert_infeasible(&source);
}

#[test]
fn test_threeedgecoloring_to_ksatisfiability_paper_example() {
    let source = ThreeEdgeColoring::new(SimpleGraph::new(
        6,
        vec![
            (0, 1),
            (0, 2),
            (1, 2),
            (3, 4),
            (3, 5),
            (4, 5),
            (0, 3),
            (1, 4),
        ],
    ));
    let reduction = reduce(&source);
    assert_parameter_predictions(&source, &reduction);
    assert_eq!(reduction.target_problem().num_vars(), 24);
    assert_eq!(reduction.target_problem().num_clauses(), 50);
}

#[test]
fn test_threeedgecoloring_to_ksatisfiability_rejects_invalid_assignments() {
    // Both edges of the path use color 0.
    let source = ThreeEdgeColoring::new(SimpleGraph::path(3));
    assert_rejects(&source, vec![true, false, false, true, false, false]);
}
