use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

fn cover(primary: usize, secondary: usize, rows: &[&[usize]]) -> GeneralizedExactCover {
    let rows = rows.iter().map(|row| row.to_vec()).collect();
    GeneralizedExactCover::new(primary, secondary, rows)
}

fn reduce(source: &GeneralizedExactCover) -> ReductionGeneralizedExactCoverToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &GeneralizedExactCover) {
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

fn target_literals(source: &GeneralizedExactCover) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &GeneralizedExactCover) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &GeneralizedExactCover, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("exact-cover clauses"));
}

#[test]
fn test_generalizedexactcover_to_satisfiability_closed_loop() {
    let source = cover(3, 1, &[&[0, 3], &[1, 2], &[0, 1], &[2, 3], &[1]]);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "GeneralizedExactCover->SAT closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_generalizedexactcover_to_satisfiability_structure() {
    // Column 0 is primary and covered by all rows; column 1 is secondary.
    assert_eq!(
        target_literals(&cover(1, 1, &[&[0, 1], &[0], &[0, 1]])),
        vec![
            vec![1, 2, 3],
            vec![-1, 4],
            vec![-2, 5],
            vec![-4, 5],
            vec![-2, -4],
            vec![-3, -5],
            vec![-1, 6],
            vec![-3, -6],
        ]
    );
}

#[test]
fn test_generalizedexactcover_to_satisfiability_all_small_instances() {
    // Every split of up to two columns and every list of up to three rows.
    let rows: [&[usize]; 4] = [&[], &[0], &[1], &[0, 1]];
    for primary in 0..=2 {
        assert_equivalent_on_all_assignments(&cover(primary, 2 - primary, &[]));
        for a in rows {
            assert_equivalent_on_all_assignments(&cover(primary, 2 - primary, &[a]));
            for b in rows {
                assert_equivalent_on_all_assignments(&cover(primary, 2 - primary, &[a, b]));
                for c in rows {
                    assert_equivalent_on_all_assignments(&cover(primary, 2 - primary, &[a, b, c]));
                }
            }
        }
    }
}

#[test]
fn test_generalizedexactcover_to_satisfiability_long_column() {
    // Five rows cover the column, so its counter has 3 * 5 - 4 clauses.
    let source = cover(1, 0, &[&[0], &[0], &[0], &[0], &[0]]);
    assert_equivalent_on_all_assignments(&source);
    assert_eq!(target_literals(&source).len(), 1 + 11);
}

#[test]
fn test_generalizedexactcover_to_satisfiability_infeasible() {
    // Primary columns 0 and 1 force two rows that share secondary column 3.
    assert_infeasible(&cover(3, 1, &[&[0, 3], &[1, 3], &[2]]));
    // Primary column 1 lies in no row, which gives an empty clause.
    let uncovered = cover(2, 0, &[&[0]]);
    assert_eq!(target_literals(&uncovered), vec![vec![1], vec![]]);
    assert_infeasible(&uncovered);
}

#[test]
fn test_generalizedexactcover_to_satisfiability_rejects_invalid_assignments() {
    assert_rejects(&cover(1, 0, &[&[0], &[0]]), vec![true, true, true]);
}
