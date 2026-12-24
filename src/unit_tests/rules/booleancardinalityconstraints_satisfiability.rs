use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

/// Builds a problem from `(literals, lower, upper)` triples.
fn cardinality(
    num_vars: usize,
    constraints: &[(&[i64], usize, usize)],
) -> BooleanCardinalityConstraints {
    BooleanCardinalityConstraints::new(
        num_vars,
        constraints.iter().map(|c| c.0.to_vec()).collect(),
        constraints.iter().map(|c| c.1).collect(),
        constraints.iter().map(|c| c.2).collect(),
    )
}

fn reduce(source: &BooleanCardinalityConstraints) -> ReductionBooleanCardinalityConstraintsToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &BooleanCardinalityConstraints) {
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

fn target_literals(source: &BooleanCardinalityConstraints) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &BooleanCardinalityConstraints) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &BooleanCardinalityConstraints, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("cardinality clauses"));
}

#[test]
fn test_booleancardinalityconstraints_to_satisfiability_closed_loop() {
    let source = cardinality(4, &[(&[1, 2, 3, 4], 2, 2), (&[1, -2, 3], 0, 1)]);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "BooleanCardinalityConstraints->SAT closed loop",
    );
}

#[test]
fn test_booleancardinalityconstraints_to_satisfiability_structure() {
    // An at-most-one constraint, a clause, a cube and an impossible bound.
    let source = cardinality(
        3,
        &[
            (&[1, 2, 3], 0, 1),
            (&[1, -2, 3], 1, 3),
            (&[-1, 2], 2, 2),
            (&[3], 2, 5),
        ],
    );
    assert_eq!(
        target_literals(&source),
        vec![
            vec![-1, 4],
            vec![-2, 5],
            vec![-4, 5],
            vec![-2, -4],
            vec![-3, -5],
            vec![1, -2, 3],
            vec![-1],
            vec![2],
            vec![],
        ]
    );
}

#[test]
fn test_booleancardinalityconstraints_to_satisfiability_all_bounds() {
    // Every pair of bounds, including trivial and contradictory ones.
    for literals in [
        &[][..],
        &[1],
        &[1, -2],
        &[1, 2, 3],
        &[1, 1, -2],
        &[1, 2, -3, 4],
    ] {
        for lower in 0..=literals.len() + 1 {
            for upper in 0..=literals.len() + 1 {
                assert_equivalent_on_all_assignments(&cardinality(4, &[(literals, lower, upper)]));
            }
        }
    }
    assert_equivalent_on_all_assignments(&cardinality(2, &[]));
}

#[test]
fn test_booleancardinalityconstraints_to_satisfiability_paper_example() {
    let source = cardinality(6, &[(&[1, 2, 3, 4, 5, 6], 2, 3), (&[1, -2, 3], 0, 1)]);
    let reduction = reduce(&source);
    assert_parameter_predictions(&source, &reduction);
    let target = reduction.target_problem();
    assert_eq!(target.num_vars(), 24);
    assert_eq!(target.num_clauses(), 56);
    assert_eq!(target.num_literals(), 183);
}

#[test]
fn test_booleancardinalityconstraints_to_satisfiability_sizes_on_long_lists() {
    // Too long for brute force. Bounds 2 and d - 2 need adders on both sides.
    for d in [8, 16, 64] {
        let literals: Vec<i64> = (1..=d).collect();
        let d = literals.len();
        for (lower, upper) in [(d - 2, 2), (2, d - 2), (d + 1, 2)] {
            let source = cardinality(d, &[(&literals, lower, upper)]);
            assert_parameter_predictions(&source, &reduce(&source));
        }
    }
}

#[test]
fn test_booleancardinalityconstraints_to_satisfiability_infeasible() {
    // At most one of x1, x2, x3 leaves at most two true variables.
    assert_infeasible(&cardinality(
        4,
        &[(&[1, 2, 3, 4], 3, 4), (&[1, 2, 3], 0, 1)],
    ));
    assert_infeasible(&cardinality(4, &[(&[1, 2, 3, 4], 3, 2)]));
}

#[test]
fn test_booleancardinalityconstraints_to_satisfiability_rejects_invalid_assignments() {
    assert_rejects(&cardinality(2, &[(&[1, 2], 1, 1)]), vec![true, true]);
}
