use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::BTreeSet;

type Graph<'a> = (&'a [(i64, i64)], i64);

fn circuits(num_inputs: usize, left: Graph, right: Graph) -> CircuitInequivalence {
    CircuitInequivalence::new(
        num_inputs,
        left.0.to_vec(),
        left.1,
        right.0.to_vec(),
        right.1,
    )
}

const FACTORED: Graph = (&[(-2, -3), (1, -4)], 5);

fn reduce(source: &CircuitInequivalence) -> ReductionCircuitInequivalenceTo3SAT {
    ReduceTo::<KSatisfiability<K3>>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the sizes, that extraction accepts exactly the satisfying
/// assignments, and that it reaches exactly the source solutions.
fn assert_equivalent_on_all_assignments(source: &CircuitInequivalence) {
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

fn target_literals(source: &CircuitInequivalence) -> Vec<Vec<i64>> {
    reduce(source)
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

fn assert_infeasible(source: &CircuitInequivalence) {
    let solver = BruteForce::new();
    assert!(solver.solve(source).unwrap().is_none());
    assert!(
        solver
            .solve(reduce(source).target_problem())
            .unwrap()
            .is_none()
    );
}

fn assert_rejects(source: &CircuitInequivalence, violating: Vec<bool>) {
    let reduction = reduce(source);
    let n = reduction.target_problem().num_vars();
    assert!(reduction.extract_solution(&vec![false; n + 1]).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    let error = reduction.extract_solution(&violating).unwrap_err();
    assert!(error.to_string().contains("the outputs differ"));
}

#[test]
fn test_circuitinequivalence_to_ksatisfiability_closed_loop() {
    let source = circuits(3, FACTORED, (&[(1, 2), (2, 3), (-4, -5)], -6));
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "CircuitInequivalence->3-SAT closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_circuitinequivalence_to_ksatisfiability_structure() {
    // Node 3 is variable 3 on the left; nodes 3 and 4 are 4 and 5 on the right.
    let source = circuits(2, (&[(1, -2)], -3), (&[(-1, 2), (-3, 2)], 4));
    assert_eq!(
        target_literals(&source),
        vec![
            vec![1, -3, -3],
            vec![-2, -3, -3],
            vec![-1, 2, 3],
            vec![-1, -4, -4],
            vec![2, -4, -4],
            vec![1, -2, 4],
            vec![-4, -5, -5],
            vec![2, -5, -5],
            vec![4, -2, 5],
            vec![-3, 5, 5],
            vec![3, -5, -5],
        ]
    );
}

#[test]
fn test_circuitinequivalence_to_ksatisfiability_all_single_gates() {
    // Every gate over two inputs on both sides, with every output.
    let literals = [1, -1, 2, -2];
    for a in literals {
        for b in literals {
            for c in literals {
                for left_output in [1, -2, 3, -3] {
                    for right_output in [2, 3, -3] {
                        assert_equivalent_on_all_assignments(&circuits(
                            2,
                            (&[(a, b)], left_output),
                            (&[(c, 2)], right_output),
                        ));
                    }
                }
            }
        }
    }
}

#[test]
fn test_circuitinequivalence_to_ksatisfiability_without_gates() {
    for left in [1, -1, 2, -2] {
        for right in [1, -1, 2, -2] {
            assert_equivalent_on_all_assignments(&circuits(2, (&[], left), (&[], right)));
        }
    }
}

#[test]
fn test_circuitinequivalence_to_ksatisfiability_infeasible() {
    // The distributive law, and a circuit against itself.
    assert_infeasible(&circuits(3, FACTORED, (&[(1, 2), (1, 3), (-4, -5)], -6)));
    assert_infeasible(&circuits(3, FACTORED, FACTORED));
}

#[test]
fn test_circuitinequivalence_to_ksatisfiability_rejects_invalid_assignments() {
    // The inputs distinguish the circuits, but the gate has the wrong value.
    let source = circuits(2, (&[(1, 2)], 3), (&[], 1));
    assert_rejects(&source, vec![true, true, false]);
}
