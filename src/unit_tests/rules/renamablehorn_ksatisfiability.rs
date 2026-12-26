use super::*;
use crate::models::formula::CNFClause;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

fn renamable_horn(num_vars: usize, clauses: &[&[i64]]) -> RenamableHorn {
    RenamableHorn::new(
        num_vars,
        clauses
            .iter()
            .map(|clause| CNFClause::new(clause.to_vec()))
            .collect(),
    )
}

fn reduce(source: &RenamableHorn) -> ReductionRenamableHornTo2SAT {
    ReduceTo::<KSatisfiability<K2>>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &RenamableHorn) {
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

fn target_literals(source: &RenamableHorn) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &RenamableHorn) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &RenamableHorn, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("two positive literals"));
}

#[test]
fn test_renamablehorn_to_ksatisfiability_closed_loop() {
    let source = renamable_horn(3, &[&[1, 2], &[-1, 3], &[1, -2, -3]]);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "RenamableHorn->2-SAT closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_renamablehorn_to_ksatisfiability_structure() {
    // The clauses' distinct literals in increasing order are {-2, 1, 3} and {1}.
    assert_eq!(
        target_literals(&renamable_horn(3, &[&[1, -2, 3, 1], &[1, 1], &[]])),
        vec![
            vec![-2, 4],
            vec![1, 5],
            vec![-4, 5],
            vec![1, -4],
            vec![3, -5],
        ]
    );
}

#[test]
fn test_renamablehorn_to_ksatisfiability_every_short_clause() {
    // Includes all repeated and opposite-literal patterns.
    let literals = [1, -1, 2, -2, 3, -3];
    for a in literals {
        assert_equivalent_on_all_assignments(&renamable_horn(3, &[&[a]]));
        for b in literals {
            for c in literals {
                assert_equivalent_on_all_assignments(&renamable_horn(3, &[&[a, b, c]]));
                assert_equivalent_on_all_assignments(&renamable_horn(3, &[&[a, b], &[b, c]]));
            }
        }
    }
    assert_equivalent_on_all_assignments(&renamable_horn(0, &[&[]]));
}

#[test]
fn test_renamablehorn_to_ksatisfiability_long_clause() {
    // Five distinct literals, so the counter has 3 * 5 - 4 clauses.
    let source = renamable_horn(5, &[&[1, -2, 3, 4, -5]]);
    assert_equivalent_on_all_assignments(&source);
    assert_eq!(target_literals(&source).len(), 11);
}

#[test]
fn test_renamablehorn_to_ksatisfiability_infeasible() {
    assert_infeasible(&renamable_horn(
        3,
        &[&[1, 2], &[1, -2], &[-1, 2], &[-1, -2], &[1, 3]],
    ));
}

#[test]
fn test_renamablehorn_to_ksatisfiability_rejects_invalid_assignments() {
    // Neither variable is flipped, so (x1 OR x2) keeps two positive literals.
    assert_rejects(&renamable_horn(2, &[&[1, 2]]), vec![false, false, true]);
}
