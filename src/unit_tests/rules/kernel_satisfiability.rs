use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::topology::SimpleDigraph;
use crate::traits::Problem;
use crate::types::Or;

fn kernel(num_vertices: usize, arcs: &[(usize, usize)]) -> Kernel {
    Kernel::new(SimpleDigraph::new(num_vertices, arcs.to_vec()))
}

fn canonical_source() -> Kernel {
    kernel(5, &[(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (4, 0), (4, 1)])
}

fn reduce(source: &Kernel) -> ReductionKernelToSAT {
    ReduceTo::<Satisfiability>::reduce_to(source).expect("reduction should succeed")
}

fn literals(reduction: &ReductionKernelToSAT) -> Vec<Vec<i64>> {
    reduction
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect()
}

/// Checks the exact sizes, agreement on every assignment, unchanged extraction
/// of witnesses, and rejection of all other assignments.
fn assert_equivalent_on_all_assignments(source: &Kernel) {
    let reduction = reduce(source);
    let target = reduction.target_problem();
    let (n, m) = (source.num_vertices(), source.num_arcs());
    assert_eq!(target.num_vars(), n);
    assert_eq!(target.num_clauses(), n + m);
    assert_eq!(target.num_literals(), n + 3 * m);
    assert_parameter_predictions(source, &reduction);

    for mask in 0..1usize << n {
        let assignment: Vec<bool> = (0..n).map(|v| (mask >> v) & 1 == 1).collect();
        let is_kernel = source.evaluate(&assignment).unwrap();
        assert_eq!(is_kernel, target.evaluate(&assignment).unwrap());
        match reduction.extract_solution(&assignment) {
            Ok(extracted) => {
                assert!(is_kernel.0, "accepted non-kernel {assignment:?}");
                assert_eq!(extracted, assignment);
            }
            Err(_) => assert!(!is_kernel.0, "rejected kernel {assignment:?}"),
        }
    }
}

#[test]
fn test_kernel_to_satisfiability_closed_loop() {
    let source = canonical_source();
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "Kernel->SAT closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_kernel_to_satisfiability_structure() {
    // A digon between 0 and 1, and an arc into the sink 2.
    let reduction = reduce(&kernel(3, &[(0, 1), (1, 0), (1, 2)]));
    assert_eq!(
        literals(&reduction),
        vec![
            vec![-1, -2],
            vec![-2, -1],
            vec![-2, -3],
            vec![1, 2],
            vec![2, 1, 3],
            vec![3],
        ]
    );
}

#[test]
fn test_kernel_to_satisfiability_all_digraphs_up_to_three_vertices() {
    for n in 0..=3 {
        let pairs: Vec<_> = (0..n)
            .flat_map(|u| (0..n).filter(move |&v| v != u).map(move |v| (u, v)))
            .collect();
        for mask in 0..1usize << pairs.len() {
            let arcs: Vec<_> = (0..pairs.len())
                .filter(|i| (mask >> i) & 1 == 1)
                .map(|i| pairs[i])
                .collect();
            assert_equivalent_on_all_assignments(&kernel(n, &arcs));
        }
    }
}

#[test]
fn test_kernel_to_satisfiability_odd_cycle_is_infeasible() {
    let source = kernel(3, &[(0, 1), (1, 2), (2, 0)]);
    let reduction = reduce(&source);
    let solver = BruteForce::new();
    assert!(solver.solve(&source).unwrap().is_none());
    assert!(solver.solve(reduction.target_problem()).unwrap().is_none());
}

#[test]
fn test_kernel_to_satisfiability_maps_truth_value_identically() {
    let reduction = reduce(&canonical_source());
    for value in [Or(true), Or(false)] {
        assert_eq!(
            crate::rules::AggregateReductionResult::extract_value(&reduction, value).unwrap(),
            value
        );
    }
}

#[test]
fn test_kernel_to_satisfiability_rejects_invalid_assignments() {
    let reduction = reduce(&canonical_source());
    // Wrong lengths.
    assert!(reduction.extract_solution(&vec![true; 4]).is_err());
    assert!(reduction.extract_solution(&vec![false; 6]).is_err());
    // {3} leaves vertex 0 unabsorbed; {0, 1, 3} is not independent.
    for selection in [
        vec![false, false, false, true, false],
        vec![true, true, false, true, false],
    ] {
        let error = reduction.extract_solution(&selection).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("does not satisfy the kernel clauses")
        );
    }
}
