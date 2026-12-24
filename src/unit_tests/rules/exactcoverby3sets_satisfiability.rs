use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use crate::types::Or;
use std::collections::BTreeSet;

fn canonical_source() -> ExactCoverBy3Sets {
    ExactCoverBy3Sets::new(6, vec![[0, 1, 2], [3, 4, 5], [0, 3, 4], [0, 1, 5]])
}

fn reduce(source: &ExactCoverBy3Sets) -> ReductionX3CToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

fn sizes(source: &ExactCoverBy3Sets) -> (usize, usize, usize) {
    let reduction = reduce(source);
    let target = reduction.target_problem();
    (
        target.num_vars(),
        target.num_clauses(),
        target.num_literals(),
    )
}

/// Checks that the extracted selections of all target witnesses are exactly
/// the exact covers, and that the size bounds hold. Returns the covers.
fn assert_covers_match(source: &ExactCoverBy3Sets) -> BTreeSet<Vec<bool>> {
    let reduction = reduce(source);
    assert_parameter_predictions(source, &reduction);
    let solver = BruteForce::new();
    let covers: BTreeSet<_> = solver
        .find_all_witnesses(source)
        .unwrap()
        .into_iter()
        .collect();
    let extracted: BTreeSet<_> = solver
        .find_all_witnesses(reduction.target_problem())
        .unwrap()
        .iter()
        .map(|witness| reduction.extract_solution(witness).unwrap())
        .collect();
    assert_eq!(extracted, covers, "{:?}", source.subsets());
    covers
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_closed_loop() {
    let source = canonical_source();
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "X3C->SAT closed loop",
    );
    assert_eq!(sizes(&source), (10, 19, 38));
    assert_eq!(
        assert_covers_match(&source),
        [vec![true, true, false, false]].into()
    );
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_structure() {
    // Element 0 lies in three subsets, 1 and 2 in two, 3 and 4 in one, 5 in none.
    let reduction = reduce(&ExactCoverBy3Sets::new(
        6,
        vec![[0, 1, 2], [0, 1, 3], [0, 2, 4]],
    ));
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
            vec![-1, 4],
            vec![-2, 5],
            vec![-4, 5],
            vec![-2, -4],
            vec![-3, -5],
            vec![1, 2],
            vec![-1, 6],
            vec![-2, -6],
            vec![1, 3],
            vec![-1, 7],
            vec![-3, -7],
            vec![2],
            vec![3],
            vec![],
        ]
    );
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_all_small_families() {
    let mut triples = Vec::new();
    for a in 0..6 {
        for b in a + 1..6 {
            for c in b + 1..6 {
                triples.push([a, b, c]);
            }
        }
    }
    let mut feasible = 0;
    for i in 0..triples.len() {
        for j in i..triples.len() {
            let source = ExactCoverBy3Sets::new(6, vec![triples[i], triples[j]]);
            feasible += usize::from(!assert_covers_match(&source).is_empty());
        }
    }
    // Each triple pairs with its complement.
    assert_eq!(feasible, 10);
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_duplicate_subsets() {
    let covers = assert_covers_match(&ExactCoverBy3Sets::new(3, vec![[0, 1, 2]; 3]));
    assert_eq!(
        covers,
        [
            vec![true, false, false],
            vec![false, true, false],
            vec![false, false, true],
        ]
        .into()
    );
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_nine_elements() {
    let covers = assert_covers_match(&ExactCoverBy3Sets::new(
        9,
        vec![[0, 4, 8], [1, 3, 5], [2, 6, 7], [0, 1, 2], [3, 4, 5]],
    ));
    assert_eq!(covers, [vec![true, true, true, false, false]].into());
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_infeasible() {
    // Every subset contains element 0, but two disjoint subsets are needed.
    let overlapping = ExactCoverBy3Sets::new(6, vec![[0, 1, 2], [0, 3, 4], [0, 1, 5]]);
    assert_eq!(sizes(&overlapping), (6, 13, 23));
    assert!(assert_covers_match(&overlapping).is_empty());
    // Elements 3 to 5 lie in no subset.
    let uncovered = ExactCoverBy3Sets::new(6, vec![[0, 1, 2]]);
    assert!(assert_covers_match(&uncovered).is_empty());
    assert!(assert_covers_match(&ExactCoverBy3Sets::new(3, vec![])).is_empty());
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_empty_universe() {
    let source = ExactCoverBy3Sets::new(0, vec![]);
    assert_eq!(sizes(&source), (0, 0, 0));
    assert_eq!(assert_covers_match(&source), [vec![]].into());
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_maps_truth_value_identically() {
    let reduction = reduce(&canonical_source());
    for value in [Or(true), Or(false)] {
        assert_eq!(
            crate::rules::AggregateReductionResult::extract_value(&reduction, value).unwrap(),
            value
        );
    }
}

#[test]
fn test_exactcoverby3sets_to_satisfiability_rejects_invalid_assignments() {
    let reduction = reduce(&canonical_source());
    // The bare subset selection omits the counter variables.
    assert!(
        reduction
            .extract_solution(&vec![true, true, false, false])
            .is_err()
    );
    assert!(reduction.extract_solution(&vec![true; 11]).is_err());

    let witness = vec![true, true, false, false, true, true, true, true, true, true];
    assert_eq!(
        reduction.extract_solution(&witness).unwrap(),
        vec![true, true, false, false]
    );
    // An exact cover with a counter variable that contradicts it, and no cover.
    let mut wrong_counter = witness;
    wrong_counter[4] = false;
    for assignment in [wrong_counter, vec![false; 10]] {
        assert!(
            reduction
                .target_problem()
                .evaluate(&assignment)
                .is_ok_and(|value| !value.0)
        );
        let error = reduction.extract_solution(&assignment).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("does not satisfy the exact-cover clauses")
        );
    }
}
