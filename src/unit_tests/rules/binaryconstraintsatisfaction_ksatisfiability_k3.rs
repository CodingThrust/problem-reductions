use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

type Conflict = (usize, usize, usize, usize);

fn csp(domain_sizes: &[usize], conflicts: &[Conflict]) -> BinaryConstraintSatisfaction<K3> {
    BinaryConstraintSatisfaction::new(domain_sizes.to_vec(), conflicts.to_vec())
}

fn reduce(source: &BinaryConstraintSatisfaction<K3>) -> ReductionBinaryCSPTo3SAT {
    ReduceTo::<KSatisfiability<K3>>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &BinaryConstraintSatisfaction<K3>) {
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

fn target_literals(source: &BinaryConstraintSatisfaction<K3>) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &BinaryConstraintSatisfaction<K3>) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &BinaryConstraintSatisfaction<K3>, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("without conflicts"));
}

#[test]
fn test_binaryconstraintsatisfaction_k3_to_ksatisfiability_closed_loop() {
    let source = csp(
        &[2, 3, 1],
        &[(0, 0, 1, 0), (0, 1, 1, 1), (1, 0, 2, 0), (1, 2, 2, 0)],
    );
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "BinaryConstraintSatisfaction/K3->KSatisfiability<K3> closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_binaryconstraintsatisfaction_k3_to_ksatisfiability_structure() {
    assert_eq!(
        target_literals(&csp(&[1, 2, 3], &[(1, 1, 0, 0)])),
        vec![
            vec![1, 1, 1],
            vec![2, 3, 3],
            vec![4, 5, 6],
            vec![-3, -1, -1],
        ]
    );
}

#[test]
fn test_binaryconstraintsatisfaction_k3_to_ksatisfiability_all_small_instances() {
    // Every set of conflicts between two variables.
    let domains: &[&[usize]] = &[&[1, 3], &[2, 3], &[3, 3]];
    for sizes in domains {
        let pairs: Vec<Conflict> = (0..sizes[0])
            .flat_map(|a| (0..sizes[1]).map(move |b| (0, a, 1, b)))
            .collect();
        for mask in 0..1usize << pairs.len() {
            let conflicts: Vec<_> = (0..pairs.len())
                .filter(|i| (mask >> i) & 1 == 1)
                .map(|i| pairs[i])
                .collect();
            assert_equivalent_on_all_assignments(&csp(sizes, &conflicts));
        }
    }
    assert_equivalent_on_all_assignments(&csp(&[], &[]));
}

#[test]
fn test_binaryconstraintsatisfaction_k3_to_ksatisfiability_several_allowed_values() {
    // Variable 0 allows values 1 and 2; the smallest is returned.
    let reduction = reduce(&csp(&[3, 1], &[(0, 0, 1, 0)]));
    let assignment = vec![false, true, true, true];
    assert_eq!(reduction.extract_solution(&assignment).unwrap(), [1, 0]);
}

#[test]
fn test_binaryconstraintsatisfaction_k3_to_ksatisfiability_infeasible() {
    // Variable 0 forces variable 1 to 1, which rules out both values of variable 2.
    let conflicts = [(0, 0, 1, 0), (1, 1, 2, 0), (1, 1, 2, 1)];
    assert_infeasible(&csp(&[1, 2, 2], &conflicts));
}

#[test]
fn test_binaryconstraintsatisfaction_k3_to_ksatisfiability_rejects_invalid_assignments() {
    assert_rejects(&csp(&[1, 1], &[(0, 0, 1, 0)]), vec![true, true]);
    // Variable 1 has no allowed value.
    assert_rejects(&csp(&[1, 1], &[]), vec![true, false]);
}
