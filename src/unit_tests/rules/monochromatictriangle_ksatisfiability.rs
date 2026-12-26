use super::*;
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::topology::Graph;
use crate::traits::Problem;

fn source(num_vertices: usize, edges: Vec<(usize, usize)>) -> MonochromaticTriangle<SimpleGraph> {
    MonochromaticTriangle::new(SimpleGraph::new(num_vertices, edges))
}

fn reduce(source: &MonochromaticTriangle<SimpleGraph>) -> ReductionMonochromaticTriangleTo3SAT {
    ReduceTo::<KSatisfiability<K3>>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the exact sizes, agreement on every assignment, unchanged extraction
/// of witnesses, and rejection of all other assignments. Returns the witnesses.
fn assert_equivalent_on_all_assignments(
    source: &MonochromaticTriangle<SimpleGraph>,
) -> Vec<Vec<bool>> {
    let reduction = reduce(source);
    let target = reduction.target_problem();
    assert_eq!(target.num_vars(), source.num_edges());
    assert_eq!(target.num_clauses(), 2 * source.num_triangles());
    assert_eq!(target.num_literals(), 6 * source.num_triangles());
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
fn test_monochromatictriangle_to_ksatisfiability_closed_loop() {
    let source = MonochromaticTriangle::new(SimpleGraph::complete(4));
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "MonochromaticTriangle->3-SAT closed loop",
    );
    // Every triangle needs both colors: 18 of the 64 colorings of K4 qualify.
    assert_eq!(assert_equivalent_on_all_assignments(&source).len(), 18);
}

#[test]
fn test_monochromatictriangle_to_ksatisfiability_structure() {
    // Edge (2, 3) lies in no triangle. The listed edge order fixes the variables.
    let reduction = reduce(&source(4, vec![(2, 3), (1, 2), (0, 1), (0, 2)]));
    let literals: Vec<_> = reduction
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect();
    assert_eq!(literals, vec![vec![3, 4, 2], vec![-3, -4, -2]]);
}

#[test]
fn test_monochromatictriangle_to_ksatisfiability_all_small_graphs() {
    let pairs = SimpleGraph::complete(4).edges();
    for mask in 0..1usize << pairs.len() {
        let edges = (0..pairs.len())
            .filter(|i| (mask >> i) & 1 == 1)
            .map(|i| pairs[i])
            .collect();
        assert_equivalent_on_all_assignments(&source(4, edges));
    }
    assert_equivalent_on_all_assignments(&source(0, vec![]));
}

#[test]
fn test_monochromatictriangle_to_ksatisfiability_infeasible() {
    // Ramsey: every 2-coloring of K6 has a monochromatic triangle.
    let source = MonochromaticTriangle::new(SimpleGraph::complete(6));
    let reduction = reduce(&source);
    assert_eq!(reduction.target_problem().num_clauses(), 40);
    let solver = BruteForce::new();
    assert!(solver.solve(&source).unwrap().is_none());
    assert!(solver.solve(reduction.target_problem()).unwrap().is_none());
}

#[test]
fn test_monochromatictriangle_to_ksatisfiability_rejects_invalid_assignments() {
    let reduction = reduce(&MonochromaticTriangle::new(SimpleGraph::complete(3)));
    for wrong_length in [vec![true, false], vec![true, false, true, false]] {
        assert!(reduction.extract_solution(&wrong_length).is_err());
    }
    for color in [false, true] {
        let error = reduction.extract_solution(&vec![color; 3]).unwrap_err();
        assert!(error.to_string().contains("monochromatic triangle"));
    }
}
