use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

fn minesweeper(
    num_rows: usize,
    num_cols: usize,
    clues: &[(usize, usize, usize)],
) -> MinesweeperConsistency {
    MinesweeperConsistency::new(num_rows, num_cols, clues.to_vec())
}

fn reduce(source: &MinesweeperConsistency) -> ReductionMinesweeperConsistencyToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &MinesweeperConsistency) {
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

fn target_literals(source: &MinesweeperConsistency) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &MinesweeperConsistency) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &MinesweeperConsistency, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("meet every clue"));
}

#[test]
fn test_minesweeperconsistency_to_satisfiability_closed_loop() {
    let source = minesweeper(3, 3, &[(0, 0, 1), (1, 1, 3), (2, 2, 1)]);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "MinesweeperConsistency->SAT closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_minesweeperconsistency_to_satisfiability_structure() {
    // The clue sees cells 1, 2, 3; cell 4 is free.
    let source = minesweeper(2, 3, &[(0, 0, 2), (0, 1, 5)]);
    assert_eq!(source.neighborhoods()[0], (vec![1, 2], 2));
    let source = minesweeper(1, 4, &[(0, 1, 1)]);
    assert_eq!(target_literals(&source), vec![vec![-1, -2], vec![1, 2]]);
    let source = minesweeper(2, 2, &[(0, 0, 2)]);
    assert_eq!(
        target_literals(&source),
        vec![vec![-1, -2, -3], vec![1, 2], vec![1, 3], vec![2, 3]]
    );
}

#[test]
fn test_minesweeperconsistency_to_satisfiability_all_counts() {
    // Every count for eight, five, three and no unknown neighbors.
    for (rows, cols, row, col) in [(3, 3, 1, 1), (2, 3, 0, 1), (2, 2, 0, 0), (1, 1, 0, 0)] {
        for count in 0..=8 {
            let source = minesweeper(rows, cols, &[(row, col, count)]);
            assert_equivalent_on_all_assignments(&source);
        }
    }
}

#[test]
fn test_minesweeperconsistency_to_satisfiability_size_bounds_are_reached() {
    let literals = target_literals(&minesweeper(3, 3, &[(1, 1, 4)]));
    assert_eq!(literals.len(), 112);
    assert_eq!(literals.iter().map(Vec::len).sum::<usize>(), 560);
}

#[test]
fn test_minesweeperconsistency_to_satisfiability_overlapping_clues() {
    for a in 0..=3 {
        for b in 0..=5 {
            for c in 0..=3 {
                let clues = [(0, 0, a), (1, 1, b), (0, 3, c)];
                assert_equivalent_on_all_assignments(&minesweeper(2, 4, &clues));
            }
        }
    }
    assert_equivalent_on_all_assignments(&minesweeper(1, 2, &[]));
}

#[test]
fn test_minesweeperconsistency_to_satisfiability_infeasible() {
    // The corner clues need two mines next to the center.
    assert_infeasible(&minesweeper(3, 3, &[(0, 0, 1), (1, 1, 1), (2, 2, 1)]));
    // A clue above its number of unknown neighbors gives an empty clause.
    let impossible = minesweeper(1, 2, &[(0, 0, 2)]);
    assert_eq!(target_literals(&impossible), vec![Vec::<i64>::new()]);
    assert_infeasible(&impossible);
}

#[test]
fn test_minesweeperconsistency_to_satisfiability_rejects_invalid_assignments() {
    assert_rejects(&minesweeper(1, 3, &[(0, 1, 1)]), vec![true, true]);
}
