use super::*;
use crate::models::formula::CNFClause;
use crate::rules::test_helpers::{
    assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target,
};
use crate::solvers::BruteForce;
use crate::topology::Graph;

fn reduce(source: &OneInThreeSatisfiability) -> ReductionOneInThreeSATToDecisionMIS {
    ReduceTo::<DecisionMis>::reduce_to(source).unwrap()
}

fn example() -> OneInThreeSatisfiability {
    OneInThreeSatisfiability::new(
        4,
        vec![
            CNFClause::new(vec![1, 2, 3]),
            CNFClause::new(vec![-1, 3, 4]),
            CNFClause::new(vec![2, -3, -4]),
        ],
    )
}

/// Every ordered clause of three literals over variables 1..=3.
fn all_clauses() -> Vec<Vec<i64>> {
    let literals: [i64; 6] = [1, -1, 2, -2, 3, -3];
    let mut clauses = Vec::new();
    for a in literals {
        for b in literals {
            for c in literals {
                clauses.push(vec![a, b, c]);
            }
        }
    }
    clauses
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_closed_loop() {
    let source = example();
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "OneInThreeSatisfiability->DecisionMIS closed loop",
    );
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_exhaustive() {
    let clauses = all_clauses();
    // Clauses with non-decreasing literal positions represent every literal multiset.
    let sorted: Vec<&Vec<i64>> = clauses
        .iter()
        .filter(|clause| {
            let position = |lit: i64| [1, -1, 2, -2, 3, -3].iter().position(|&l| l == lit);
            clause.windows(2).all(|w| position(w[0]) <= position(w[1]))
        })
        .collect();
    assert_eq!(sorted.len(), 56);
    let mut formulas: Vec<Vec<CNFClause>> = vec![vec![]];
    formulas.extend(clauses.iter().map(|c| vec![CNFClause::new(c.clone())]));
    for a in &sorted {
        for b in &sorted {
            formulas.push(vec![
                CNFClause::new((*a).clone()),
                CNFClause::new((*b).clone()),
            ]);
        }
    }
    let (mut feasible, mut infeasible) = (0, 0);
    for formula in formulas {
        // A fourth variable occurs in no clause.
        let source = OneInThreeSatisfiability::new(4, formula);
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        if assert_feasibility_equivalence(&source, &reduction) {
            feasible += 1;
        } else {
            infeasible += 1;
        }
    }
    assert!(feasible > 100 && infeasible > 100);
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_three_clauses() {
    // Three clauses over four variables: a sample of every 97th triple of clauses.
    let clauses = all_clauses();
    let shift = |clause: &Vec<i64>| clause.iter().map(|&l| l + l.signum()).collect::<Vec<_>>();
    let mut checked = 0;
    for (index, (a, b)) in clauses
        .iter()
        .flat_map(|a| clauses.iter().map(move |b| (a, b)))
        .enumerate()
        .filter(|(index, _)| index % 97 == 0)
    {
        let c = &clauses[index % clauses.len()];
        let source = OneInThreeSatisfiability::new(
            4,
            vec![
                CNFClause::new(a.clone()),
                CNFClause::new(shift(b)),
                CNFClause::new(c.clone()),
            ],
        );
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        assert_feasibility_equivalence(&source, &reduction);
        checked += 1;
    }
    assert!(checked > 400);
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_repeated_literals() {
    let local_count = |literals: Vec<i64>| {
        let source = OneInThreeSatisfiability::new(3, vec![CNFClause::new(literals)]);
        reduce(&source)
            .target_problem()
            .inner()
            .graph()
            .num_vertices()
    };
    // Three distinct variables: each literal alone.
    assert_eq!(local_count(vec![1, -2, 3]), 3);
    // (x, x, x) never has exactly one true occurrence.
    assert_eq!(local_count(vec![1, 1, 1]), 0);
    // (x, x, y): only x = false, y = true.
    assert_eq!(local_count(vec![1, 1, 2]), 1);
    // (x, !x, y): y = false and x free.
    assert_eq!(local_count(vec![1, -1, 2]), 2);
    // (x, x, !x): only x = false.
    assert_eq!(local_count(vec![1, 1, -1]), 1);
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_free_variable_false() {
    let source = OneInThreeSatisfiability::new(3, vec![CNFClause::new(vec![1, 1, 2])]);
    let reduction = reduce(&source);
    assert_eq!(
        reduction.extract_solution(&vec![true]).unwrap(),
        vec![false, true, false]
    );
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_infeasible() {
    // (x1, x2, x3) and (!x1, !x2, !x3): exactly one true and exactly two true.
    let source = OneInThreeSatisfiability::new(
        3,
        vec![
            CNFClause::new(vec![1, 2, 3]),
            CNFClause::new(vec![-1, -2, -3]),
        ],
    );
    let reduction = reduce(&source);
    assert!(BruteForce::new().solve(&source).unwrap().is_none());
    assert!(
        BruteForce::new()
            .find_all_witnesses(reduction.target_problem())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_structure() {
    let reduction = reduce(&example());
    let target = reduction.target_problem();
    assert_eq!(*target.bound(), 3);
    let graph = target.inner().graph();
    assert_eq!(graph.num_vertices(), 9);
    // Clause cliques.
    assert!(graph.has_edge(0, 1) && graph.has_edge(1, 2) && graph.has_edge(0, 2));
    // Clause 0 "x1 true" (vertex 0) and clause 1 "x1 false, x3 false, x4 false" (vertex 3).
    assert!(graph.has_edge(0, 3));
    // The canonical witness 0, 5, 7 is independent.
    assert!(!graph.has_edge(0, 5) && !graph.has_edge(0, 7) && !graph.has_edge(5, 7));
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_rejects_missing_clause() {
    let reduction = reduce(&example());
    let mut config = vec![false; 9];
    config[0] = true;
    config[5] = true;
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_rejects_disagreement() {
    let reduction = reduce(&example());
    let mut config = vec![false; 9];
    for piece in [0, 3, 7] {
        config[piece] = true;
    }
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_oneinthreesatisfiability_to_decisionmaximumindependentset_rejects_wrong_length() {
    let reduction = reduce(&example());
    assert!(reduction.extract_solution(&vec![true; 3]).is_err());
}
