use super::*;
use crate::registry::{find_variant_entry, load_dyn};
use crate::rules::ReductionGraph;
use crate::rules::registry::{ReductionEntry, reduction_entries};
use crate::rules::test_helpers::{
    assert_parameter_predictions, assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::{BruteForce, SolveOutcome, SolverRequest, solve};
use crate::traits::Problem;
use crate::types::Or;

fn one_in_three(num_vars: usize, clauses: &[[i64; 3]]) -> OneInThreeSatisfiability {
    OneInThreeSatisfiability::new(
        num_vars,
        clauses
            .iter()
            .map(|clause| CNFClause::new(clause.to_vec()))
            .collect(),
    )
}

fn canonical_source() -> OneInThreeSatisfiability {
    one_in_three(4, &[[1, 2, 3], [-1, 3, 4], [2, -3, -4]])
}

fn reduce(source: &OneInThreeSatisfiability) -> ReductionOneInThreeSATTo3SAT {
    ReduceTo::<KSatisfiability<K3>>::reduce_to(source).expect("reduction should succeed")
}

/// Checks the exact sizes, agreement on every assignment, unchanged extraction
/// of witnesses, and rejection of all other assignments. Returns the witnesses.
fn assert_equivalent_on_all_assignments(source: &OneInThreeSatisfiability) -> Vec<Vec<bool>> {
    let reduction = reduce(source);
    let target = reduction.target_problem();
    let n = source.num_vars();
    assert_eq!(target.num_vars(), n);
    assert_eq!(target.num_clauses(), 4 * source.num_clauses());
    assert_eq!(target.num_literals(), 12 * source.num_clauses());
    assert_parameter_predictions(source, &reduction);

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
fn test_oneinthreesatisfiability_to_ksatisfiability_closed_loop() {
    let source = canonical_source();
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduce(&source),
        "1-in-3 SAT->3-SAT closed loop",
    );
    assert_equivalent_on_all_assignments(&source);
}

#[test]
fn test_oneinthreesatisfiability_to_ksatisfiability_structure() {
    let reduction = reduce(&one_in_three(3, &[[1, -2, 3]]));
    let literals: Vec<_> = reduction
        .target_problem()
        .clauses()
        .iter()
        .map(|clause| clause.literals.clone())
        .collect();
    assert_eq!(
        literals,
        vec![
            vec![1, -2, 3],
            vec![-1, 2, 2],
            vec![-1, -3, -3],
            vec![2, -3, -3],
        ]
    );
}

#[test]
fn test_oneinthreesatisfiability_to_ksatisfiability_every_clause_shape() {
    // Every ordered clause over three signed variables, which includes all
    // repeated and opposite-literal patterns.
    let literals = [1, -1, 2, -2, 3, -3];
    for a in literals {
        for b in literals {
            for c in literals {
                assert_equivalent_on_all_assignments(&one_in_three(3, &[[a, b, c]]));
            }
        }
    }
}

#[test]
fn test_oneinthreesatisfiability_to_ksatisfiability_counts_occurrences() {
    // A true x1 fills two positions of (x1, x1, x2), so only x2 may be true.
    assert_eq!(
        assert_equivalent_on_all_assignments(&one_in_three(2, &[[1, 1, 2]])),
        vec![vec![false, true]]
    );
    // One of x1 and ¬x1 is always true, so x2 must be false.
    assert_eq!(
        assert_equivalent_on_all_assignments(&one_in_three(2, &[[1, -1, 2]])),
        vec![vec![false, false], vec![true, false]]
    );
    // x1 fills either no position or all three.
    assert!(assert_equivalent_on_all_assignments(&one_in_three(1, &[[1, 1, 1]])).is_empty());
}

#[test]
fn test_oneinthreesatisfiability_to_ksatisfiability_empty_formula() {
    for num_vars in [0, 2] {
        let witnesses = assert_equivalent_on_all_assignments(&one_in_three(num_vars, &[]));
        assert_eq!(witnesses.len(), 1 << num_vars);
    }
}

#[test]
fn test_oneinthreesatisfiability_to_ksatisfiability_infeasible() {
    let source = one_in_three(3, &[[1, 2, 3], [-1, -2, -3]]);
    let reduction = reduce(&source);
    let solver = BruteForce::new();
    assert!(solver.solve(&source).unwrap().is_none());
    assert!(solver.solve(reduction.target_problem()).unwrap().is_none());
    for value in [Or(true), Or(false)] {
        assert_eq!(
            crate::rules::AggregateReductionResult::extract_value(&reduction, value).unwrap(),
            value
        );
    }
}

#[test]
fn test_oneinthreesatisfiability_to_ksatisfiability_rejects_invalid_assignments() {
    let reduction = reduce(&canonical_source());
    assert!(reduction.extract_solution(&vec![true; 3]).is_err());
    assert!(reduction.extract_solution(&vec![false; 5]).is_err());
    // All false leaves (x1, x2, x3) without a true position; x1 = x2 = 1 gives it two.
    for assignment in [
        vec![false, false, false, false],
        vec![true, true, false, true],
    ] {
        let error = reduction.extract_solution(&assignment).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("does not satisfy the exactly-one clauses")
        );
    }
}

fn downstream_rules() -> impl Iterator<Item = &'static ReductionEntry> {
    reduction_entries().into_iter().filter(|entry| {
        entry.source_name == "KSatisfiability"
            && entry.source_variant() == KSatisfiability::<K3>::variant()
            && entry.reduce_fn.is_some()
    })
}

/// Sends the padded 3-SAT formula through one downstream rule, solves that
/// target exactly, and extracts back to the one-in-three source.
fn solve_through(source: &OneInThreeSatisfiability, entry: &ReductionEntry) -> Option<Vec<bool>> {
    let reduction = reduce(source);
    let downstream = (entry.reduce_fn.unwrap())(reduction.target_problem()).unwrap();
    let variant = ReductionGraph::variant_to_map(&entry.target_variant());
    let json = (find_variant_entry(entry.target_name, &variant)
        .unwrap()
        .serialize_fn)(downstream.target_problem_any())
    .unwrap();
    let target = load_dyn(entry.target_name, &variant, json).unwrap();
    let outcome = solve(&target, SolverRequest::Default)
        .unwrap_or_else(|error| panic!("{}: {error}", entry.target_name))
        .outcome;
    let SolveOutcome::Optimal {
        solution,
        evaluation,
    } = outcome
    else {
        return None;
    };
    let solution = downstream.target_solution_from_json(solution).unwrap();
    let assignment = match downstream.extract_solution_dyn(solution.as_ref()) {
        Ok(assignment) => assignment,
        Err(error) => {
            // An optimization target always has an optimum, which its rule rejects
            // when it does not certify the formula. A satisfied target must decode.
            assert_ne!(evaluation, "Or(true)", "{}: {error}", entry.target_name);
            return None;
        }
    };
    let assignment = assignment.downcast::<Vec<bool>>().unwrap();
    Some(reduction.extract_solution(&assignment).unwrap())
}

/// Checks that every downstream rule except `skipped` returns a source witness
/// when one exists and none otherwise.
fn assert_answer_survives_downstream(source: &OneInThreeSatisfiability, skipped: &[&str]) {
    let feasible = BruteForce::new().solve(source).unwrap().is_some();
    assert!(downstream_rules().count() > skipped.len());
    for entry in downstream_rules().filter(|entry| !skipped.contains(&entry.target_name)) {
        let assignment = solve_through(source, entry);
        assert_eq!(assignment.is_some(), feasible, "{}", entry.target_name);
        if let Some(assignment) = assignment {
            assert_eq!(
                source.evaluate(&assignment).unwrap(),
                Or(true),
                "{}",
                entry.target_name
            );
        }
    }
}

#[test]
fn test_padded_repeated_literals_preserve_yes_through_every_downstream_rule() {
    // The formula contains (¬x1, ¬x1, ¬x1) and (¬x1, ¬x2, ¬x2).
    assert_answer_survives_downstream(&one_in_three(2, &[[1, 1, 2]]), &[]);
}

#[test]
fn test_padded_opposite_literals_preserve_yes_through_every_downstream_rule() {
    // The formula contains the tautology (¬x1, x1, x1).
    assert_answer_survives_downstream(&one_in_three(2, &[[1, -1, 2]]), &[]);
}

#[test]
fn test_padded_clauses_preserve_no_through_downstream_rules() {
    // The 107-element cyclic ordering takes the ILP too long to refute. That rule's
    // own tests show its clause gadget is infeasible when every literal is false.
    assert_answer_survives_downstream(&one_in_three(1, &[[1, 1, 1]]), &["CyclicOrdering"]);
}

#[test]
fn test_padded_multi_clause_formula_preserves_yes_through_fast_downstream_rules() {
    // Solving these targets would exceed the time limit for one test.
    let slow = [
        "AcyclicPartition",
        "BicliqueCover",
        "CyclicOrdering",
        "TimetableDesign",
    ];
    assert_answer_survives_downstream(&canonical_source(), &slow);
}

#[test]
fn test_padded_multi_clause_formula_preserves_no_through_fast_downstream_rules() {
    let slow = ["BicliqueCover", "CyclicOrdering"];
    assert_answer_survives_downstream(&one_in_three(3, &[[1, 2, 3], [-1, -2, -3]]), &slow);
}
