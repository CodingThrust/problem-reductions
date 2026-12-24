use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;

fn source(num_vars: usize, disjuncts: &[&[i64]]) -> NonTautology {
    let disjuncts = disjuncts.iter().map(|disjunct| disjunct.to_vec()).collect();
    NonTautology::new(num_vars, disjuncts).unwrap()
}

fn reduce(source: &NonTautology) -> ReductionNonTautologyToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the exact sizes, agreement on every assignment, unchanged extraction
/// of witnesses, and rejection of all other assignments. Returns the witnesses.
fn assert_equivalent_on_all_assignments(source: &NonTautology) -> Vec<Vec<bool>> {
    let reduction = reduce(source);
    let target = reduction.target_problem();
    assert_eq!(target.num_vars(), source.num_vars());
    assert_eq!(target.num_clauses(), source.num_disjuncts());
    assert_eq!(target.num_literals(), source.num_literals());
    assert_parameter_predictions(source, &reduction);

    let n = target.num_vars();
    let mut witnesses = Vec::new();
    for mask in 0..1usize << n {
        let assignment: Vec<bool> = (0..n).map(|i| (mask >> i) & 1 == 1).collect();
        let satisfied = source.evaluate(&assignment).unwrap();
        assert_eq!(satisfied, target.evaluate(&assignment).unwrap());
        match reduction.extract_solution(&assignment) {
            Ok(extracted) => {
                assert!(satisfied.0, "accepted non-witness {assignment:?}");
                assert_eq!(extracted, assignment);
                witnesses.push(assignment);
            }
            Err(_) => assert!(!satisfied.0, "rejected witness {assignment:?}"),
        }
    }
    witnesses
}

#[test]
fn test_nontautology_to_satisfiability_closed_loop() {
    let source = source(3, &[&[1, 2], &[-1, 3], &[-2, -3]]);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "NonTautology->SAT closed loop",
    );
    assert_eq!(
        assert_equivalent_on_all_assignments(&source),
        vec![vec![false, true, false], vec![true, false, true]]
    );
}

#[test]
fn test_nontautology_to_satisfiability_structure() {
    let reduction = reduce(&source(3, &[&[1, -2, 3], &[], &[-1, -1]]));
    let literals: Vec<_> = reduction
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect();
    assert_eq!(literals, vec![vec![-1, 2, -3], vec![], vec![1, 1]]);
}

#[test]
fn test_nontautology_to_satisfiability_every_short_disjunct() {
    // Includes all repeated and opposite-literal patterns.
    let literals = [1, -1, 2, -2, 3, -3];
    for a in literals {
        assert_equivalent_on_all_assignments(&source(3, &[&[a]]));
        for b in literals {
            for c in literals {
                assert_equivalent_on_all_assignments(&source(3, &[&[a, b, c]]));
                assert_equivalent_on_all_assignments(&source(3, &[&[a, b], &[c]]));
            }
        }
    }
}

#[test]
fn test_nontautology_to_satisfiability_empty_cases() {
    for num_vars in [0, 2] {
        // The empty disjunction is false everywhere; an empty disjunct is true everywhere.
        let witnesses = assert_equivalent_on_all_assignments(&source(num_vars, &[]));
        assert_eq!(witnesses.len(), 1 << num_vars);
        assert!(assert_equivalent_on_all_assignments(&source(num_vars, &[&[]])).is_empty());
    }
}

#[test]
fn test_nontautology_to_satisfiability_infeasible() {
    let tautology = source(3, &[&[1], &[-1, 2], &[-1, -2, 3], &[-1, -2, -3]]);
    let solver = BruteForce::new();
    assert!(solver.solve(&tautology).unwrap().is_none());
    let reduction = reduce(&tautology);
    assert!(solver.solve(reduction.target_problem()).unwrap().is_none());
}

#[test]
fn test_nontautology_to_satisfiability_rejects_invalid_assignments() {
    let reduction = reduce(&source(2, &[&[1, 2]]));
    assert!(reduction.extract_solution(&vec![false]).is_err());
    assert!(reduction.extract_solution(&vec![false; 3]).is_err());
    let error = reduction.extract_solution(&vec![true, true]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("does not falsify every disjunct")
    );
}
