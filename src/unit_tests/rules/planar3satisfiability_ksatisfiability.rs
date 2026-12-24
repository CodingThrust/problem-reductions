use super::*;
use crate::models::formula::CNFClause;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;

fn formula(num_vars: usize, clauses: &[[i64; 3]]) -> Planar3Satisfiability {
    Planar3Satisfiability::new(
        num_vars,
        clauses.iter().map(|c| CNFClause::new(c.to_vec())).collect(),
    )
}

#[test]
fn test_planar3satisfiability_to_ksatisfiability_closed_loop() {
    let source = formula(4, &[[1, 2, 3], [-1, 2, 4], [1, -3, 4], [-2, 3, -4]]);
    let reduction = source.reduce_to().unwrap();
    assert_parameter_predictions(&source, &reduction);
    assert_eq!(reduction.target_problem().clauses(), source.clauses());
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "Planar3Satisfiability -> KSatisfiability",
    );
    assert!(reduction.extract_solution(&vec![false; 4]).is_err());
    assert!(reduction.extract_solution(&vec![true; 3]).is_err());
}

#[test]
fn test_planar3satisfiability_to_ksatisfiability_infeasible_and_empty() {
    let source = formula(1, &[[1, 1, 1], [-1, -1, -1]]);
    let reduction = source.reduce_to().unwrap();
    let target = reduction.target_problem();
    assert_eq!(BruteForce::new().solve(target).unwrap(), None);

    let empty = formula(2, &[]).reduce_to().unwrap();
    assert!(empty.extract_solution(&vec![false; 2]).is_ok());
}
