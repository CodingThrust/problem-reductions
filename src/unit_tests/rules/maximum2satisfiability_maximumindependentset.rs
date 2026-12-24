use super::*;
use crate::models::formula::CNFClause;
use crate::rules::AggregateReductionResult;
use crate::rules::test_helpers::{
    assert_optimization_round_trip_from_optimization_target, assert_parameter_predictions,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;

fn check(num_vars: usize, clauses: &[[i64; 2]]) {
    let source = Maximum2Satisfiability::new(
        num_vars,
        clauses.iter().map(|c| CNFClause::new(c.to_vec())).collect(),
    );
    let reduction =
        ReduceTo::<MaximumIndependentSet<SimpleGraph, One>>::reduce_to(&source).unwrap();
    assert_parameter_predictions(&source, &reduction);
    assert_optimization_round_trip_from_optimization_target(
        &source,
        &reduction,
        "Maximum2Satisfiability -> MaximumIndependentSet",
    );
    let target = ReductionResult::target_problem(&reduction);
    let optimum = BruteForce::new().solve(target).unwrap().unwrap();
    let best = BruteForce::new().solve(&source).unwrap().unwrap();
    assert_eq!(
        reduction.extract_value(target.evaluate(&optimum).unwrap()),
        source.evaluate(&best).unwrap()
    );
}

#[test]
fn test_maximum2satisfiability_to_maximumindependentset_closed_loop() {
    check(2, &[[1, 2], [1, -2], [-1, 2], [-1, -2]]);
    // Repeated literals, a tautology, duplicate clauses, unused variables, no clauses.
    check(3, &[[1, 1], [-1, -1], [2, -2]]);
    check(4, &[[1, 2], [1, 2], [-1, -1], [-2, 4]]);
    check(2, &[]);
    check(0, &[]);
}

#[test]
fn test_maximum2satisfiability_to_maximumindependentset_all_clause_triples() {
    let literals = [1, -1, 2, -2];
    let clause = |code: usize| [literals[code % 4], literals[code / 4]];
    for first in 0..16 {
        for second in first..16 {
            for third in second..16 {
                check(2, &[clause(first), clause(second), clause(third)]);
            }
        }
    }
}

#[test]
fn test_maximum2satisfiability_to_maximumindependentset_rejects_invalid_targets() {
    let source = Maximum2Satisfiability::new(2, vec![CNFClause::new(vec![1, 2])]);
    let reduction =
        ReduceTo::<MaximumIndependentSet<SimpleGraph, One>>::reduce_to(&source).unwrap();
    assert!(reduction.extract_solution(&vec![false; 3]).is_err());
    assert!(reduction.extract_solution(&vec![true, true]).is_err());
}
