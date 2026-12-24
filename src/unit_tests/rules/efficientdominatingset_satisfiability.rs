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

/// Complete graphs, and a complete graph with three isolated vertices. These are
/// too large for brute force but reach the size bounds.
fn size_test_graphs() -> Vec<SimpleGraph> {
    let mut graphs: Vec<_> = (4..=10).map(SimpleGraph::complete).collect();
    graphs.push(SimpleGraph::new(8, SimpleGraph::complete(5).edges()));
    graphs
}

/// The number of vertices with and without neighbors.
fn split_by_degree(graph: &SimpleGraph) -> (usize, usize) {
    let isolated = (0..graph.num_vertices())
        .filter(|&v| graph.neighbors(v).is_empty())
        .count();
    (graph.num_vertices() - isolated, isolated)
}

fn reduce(source: &EfficientDominatingSet<SimpleGraph>) -> ReductionEfficientDominatingSetToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &EfficientDominatingSet<SimpleGraph>) {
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

fn target_literals(source: &EfficientDominatingSet<SimpleGraph>) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &EfficientDominatingSet<SimpleGraph>) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &EfficientDominatingSet<SimpleGraph>, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("unique-domination clauses"));
}

#[test]
fn test_efficientdominatingset_to_satisfiability_closed_loop() {
    let source = EfficientDominatingSet::new(SimpleGraph::cycle(6));
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "EfficientDominatingSet->SAT closed loop",
    );
}

#[test]
fn test_efficientdominatingset_to_satisfiability_structure() {
    // The path 0 - 1 - 2 beside the isolated vertex 3.
    let source = EfficientDominatingSet::new(SimpleGraph::new(4, vec![(1, 0), (1, 2)]));
    assert_eq!(
        target_literals(&source),
        vec![
            vec![1, 2],
            vec![-1, 5],
            vec![-2, -5],
            vec![1, 2, 3],
            vec![-1, 6],
            vec![-2, 7],
            vec![-6, 7],
            vec![-2, -6],
            vec![-3, -7],
            vec![2, 3],
            vec![-2, 8],
            vec![-3, -8],
            vec![4],
        ]
    );
}

#[test]
fn test_efficientdominatingset_to_satisfiability_all_small_graphs() {
    for graph in (0..=4).flat_map(all_graphs) {
        // At most 14 target variables, so every assignment is checked.
        if graph.num_vertices() + 2 * graph.num_edges() <= 14 {
            assert_equivalent_on_all_assignments(&EfficientDominatingSet::new(graph));
        }
    }
}

#[test]
fn test_efficientdominatingset_to_satisfiability_sizes_on_larger_graphs() {
    for graph in size_test_graphs() {
        let (m, (connected, isolated)) = (graph.num_edges(), split_by_degree(&graph));
        let source = EfficientDominatingSet::new(graph);
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        // A vertex of degree d >= 1 gives 3d clauses with 7d - 1 literals, and an
        // isolated vertex gives one unit clause.
        let target = reduction.target_problem();
        assert_eq!(target.num_clauses(), 6 * m + isolated);
        assert_eq!(target.num_literals(), 14 * m - connected + isolated);
    }
}

#[test]
fn test_efficientdominatingset_to_satisfiability_infeasible() {
    assert_infeasible(&EfficientDominatingSet::new(SimpleGraph::cycle(4)));
    let source = SimpleGraph::new(6, vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (1, 4)]);
    assert_infeasible(&EfficientDominatingSet::new(source));
}

#[test]
fn test_efficientdominatingset_to_satisfiability_rejects_invalid_assignments() {
    let source = EfficientDominatingSet::new(SimpleGraph::path(2));
    assert_rejects(&source, vec![true, true, true, true]);
}
