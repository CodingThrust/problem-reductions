use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

fn coloring(num_vertices: usize, edges: Vec<(usize, usize)>) -> KColoring<K3, SimpleGraph> {
    KColoring::new(SimpleGraph::new(num_vertices, edges))
}

fn reduce(source: &KColoring<K3, SimpleGraph>) -> Reduction3ColoringTo3SAT {
    ReduceTo::<KSatisfiability<K3>>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the exact sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the proper colorings.
fn assert_equivalent_on_all_assignments(source: &KColoring<K3, SimpleGraph>) {
    let reduction = reduce(source);
    let target = reduction.target_problem();
    assert_eq!(target.num_vars(), 3 * source.num_vertices());
    assert_eq!(
        target.num_clauses(),
        source.num_vertices() + 3 * source.num_edges()
    );
    assert_eq!(
        target.num_literals(),
        3 * source.num_vertices() + 9 * source.num_edges()
    );
    assert_parameter_predictions(source, &reduction);

    let n = target.num_vars();
    let mut colorings = BTreeSet::new();
    for mask in 0..1usize << n {
        let assignment: Vec<bool> = (0..n).map(|i| (mask >> i) & 1 == 1).collect();
        let satisfied = target.evaluate(&assignment).unwrap().0;
        let extracted = reduction.extract_solution(&assignment);
        assert_eq!(extracted.is_ok(), satisfied, "{assignment:?}");
        colorings.extend(extracted);
    }
    let proper = BruteForce::new().find_all_witnesses(source).unwrap();
    assert_eq!(colorings, proper.into_iter().collect());
}

#[test]
fn test_kcoloring_k3_to_ksatisfiability_closed_loop() {
    let source = KColoring::<K3, _>::new(SimpleGraph::new(
        5,
        vec![(0, 1), (0, 2), (1, 3), (2, 3), (2, 4), (3, 4)],
    ));
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "3-Coloring->3-SAT closed loop",
    );
}

#[test]
fn test_kcoloring_k3_to_ksatisfiability_structure() {
    let reduction = reduce(&coloring(2, vec![(1, 0)]));
    let literals: Vec<_> = reduction
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect();
    assert_eq!(
        literals,
        vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
            vec![-4, -1, -1],
            vec![-5, -2, -2],
            vec![-6, -3, -3],
        ]
    );
}

#[test]
fn test_kcoloring_k3_to_ksatisfiability_all_small_graphs() {
    for n in 0..=3 {
        let pairs = SimpleGraph::complete(n).edges();
        for mask in 0..1usize << pairs.len() {
            let edges = (0..pairs.len())
                .filter(|i| (mask >> i) & 1 == 1)
                .map(|i| pairs[i])
                .collect();
            assert_equivalent_on_all_assignments(&coloring(n, edges));
        }
    }
}

#[test]
fn test_kcoloring_k3_to_ksatisfiability_several_allowed_colors() {
    // Vertex 0 allows colors 1 and 2, vertex 1 only color 0. The smallest is returned.
    let reduction = reduce(&coloring(2, vec![(0, 1)]));
    let assignment = vec![false, true, true, true, false, false];
    assert_eq!(reduction.extract_solution(&assignment).unwrap(), [1, 0]);
}

#[test]
fn test_kcoloring_k3_to_ksatisfiability_infeasible() {
    let source = KColoring::<K3, _>::new(SimpleGraph::complete(4));
    let reduction = reduce(&source);
    let solver = BruteForce::new();
    assert!(solver.solve(&source).unwrap().is_none());
    assert!(solver.solve(reduction.target_problem()).unwrap().is_none());
}

#[test]
fn test_kcoloring_k3_to_ksatisfiability_rejects_invalid_assignments() {
    let reduction = reduce(&coloring(2, vec![(0, 1)]));
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![true; n - 1]).is_err());
    assert!(reduction.extract_solution(&vec![true; n + 1]).is_err());
    // Vertex 0 has no allowed color; then color 0 is allowed at both endpoints.
    for assignment in [
        vec![false, false, false, true, false, false],
        vec![true, false, false, true, false, false],
    ] {
        let error = reduction.extract_solution(&assignment).unwrap_err();
        assert!(error.to_string().contains("proper coloring"));
    }
}
