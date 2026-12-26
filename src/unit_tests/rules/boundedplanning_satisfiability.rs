use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

type Action<'a> = (&'a [usize], &'a [usize], &'a [usize]);

/// Builds a problem from `(preconditions, add effects, delete effects)` triples.
fn planning(
    num_facts: usize,
    initial: &[usize],
    goal: &[usize],
    actions: &[Action],
    horizon: usize,
) -> BoundedPlanning {
    BoundedPlanning::new(
        num_facts,
        initial.to_vec(),
        goal.to_vec(),
        actions.iter().map(|action| action.0.to_vec()).collect(),
        actions.iter().map(|action| action.1.to_vec()).collect(),
        actions.iter().map(|action| action.2.to_vec()).collect(),
        horizon,
    )
}

/// Move from A to B, move back, take the key at B, open the door at A.
const KEY_AND_DOOR: [Action; 4] = [
    (&[0], &[1], &[0]),
    (&[1], &[0], &[1]),
    (&[1], &[2], &[]),
    (&[0, 2], &[3], &[]),
];

fn reduce(source: &BoundedPlanning) -> ReductionBoundedPlanningToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &BoundedPlanning) {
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

fn target_literals(source: &BoundedPlanning) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &BoundedPlanning) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &BoundedPlanning, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("planning clauses"));
}

#[test]
fn test_boundedplanning_to_satisfiability_closed_loop() {
    // Swap the two facts in one of two steps.
    let source = planning(2, &[0], &[1], &[(&[0], &[1], &[0])], 2);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "BoundedPlanning->SAT closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_boundedplanning_to_satisfiability_structure() {
    // Facts 1, 2 before and 3, 4 after the step; actions 5, 6; counter variable 7.
    let source = planning(2, &[0], &[1], &[(&[0], &[1], &[0]), (&[], &[1], &[])], 1);
    assert_eq!(
        target_literals(&source),
        vec![
            vec![1],
            vec![-2],
            vec![-5, 1],
            vec![-5, 4],
            vec![-5, -3],
            vec![-6, 4],
            vec![-5, 7],
            vec![-6, -7],
            vec![1, -3],
            vec![-1, 3, 5],
            vec![2, -4, 5, 6],
            vec![-2, 4],
            vec![4],
        ]
    );
}

#[test]
fn test_boundedplanning_to_satisfiability_all_single_fact_actions() {
    let actions: [Action; 6] = [
        (&[], &[], &[]),
        (&[], &[0], &[]),
        (&[], &[], &[0]),
        (&[0], &[], &[]),
        (&[0], &[0], &[]),
        (&[0], &[], &[0]),
    ];
    for initial in [&[][..], &[0]] {
        for goal in [&[][..], &[0]] {
            for horizon in 0..=2 {
                assert_equivalent_on_all_assignments(&planning(1, initial, goal, &[], horizon));
                for a in actions {
                    for b in actions {
                        let source = planning(1, initial, goal, &[a, b], horizon);
                        assert_equivalent_on_all_assignments(&source);
                    }
                }
            }
        }
    }
    assert_equivalent_on_all_assignments(&planning(0, &[], &[], &[(&[], &[], &[])], 2));
}

#[test]
fn test_boundedplanning_to_satisfiability_many_actions() {
    // Five actions in one step, so the counter has 3 * 5 - 4 clauses.
    let action: Action = (&[0], &[1], &[0]);
    let source = planning(2, &[0], &[1], &[action; 5], 1);
    assert_equivalent_on_all_assignments(&source);
    assert_eq!(target_literals(&source).len(), 2 + 15 + 11 + 4 + 1);
}

#[test]
fn test_boundedplanning_to_satisfiability_paper_example() {
    let source = planning(4, &[0], &[3], &KEY_AND_DOOR, 4);
    let reduction = reduce(&source);
    assert_parameter_predictions(&source, &reduction);
    let target = reduction.target_problem();
    assert_eq!(target.num_vars(), 48);
    assert_eq!(target.num_clauses(), 113);
    assert_eq!(target.num_literals(), 245);
}

#[test]
fn test_boundedplanning_to_satisfiability_infeasible() {
    // The goal needs an action, but there is no step or no applicable action.
    assert_infeasible(&planning(2, &[0], &[1], &[(&[0], &[1], &[0])], 0));
    assert_infeasible(&planning(3, &[0], &[1], &[(&[2], &[1], &[])], 2));
    // One action deletes what the other goal needs.
    assert_infeasible(&planning(2, &[0], &[0, 1], &[(&[0], &[1], &[0])], 2));
}

#[test]
fn test_boundedplanning_to_satisfiability_rejects_invalid_assignments() {
    // Fact 0 appears without an action adding it.
    assert_rejects(&planning(1, &[], &[0], &[], 1), vec![false, true]);
}
