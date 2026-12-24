use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

fn renamable_horn(num_vars: usize, clauses: &[&[i64]]) -> RenamableHorn {
    RenamableHorn::new(
        num_vars,
        clauses
            .iter()
            .map(|clause| CNFClause::new(clause.to_vec()))
            .collect(),
    )
}

#[test]
fn test_renamable_horn_creation() {
    let problem = renamable_horn(3, &[&[1, 2], &[], &[-3, -3, 1]]);
    assert_eq!(problem.num_vars(), 3);
    assert_eq!(problem.num_clauses(), 3);
    assert_eq!(problem.num_literals(), 5);
    assert_eq!(problem.clauses()[0].literals, [1, 2]);
    assert_eq!(problem.dimensions(), [2, 2, 2]);
}

#[test]
fn test_renamable_horn_rejects_invalid_literals() {
    for literal in [0, 3, -3, i64::MIN] {
        assert!(RenamableHorn::try_new(2, vec![CNFClause::new(vec![literal])]).is_err());
    }
    let json = r#"{"num_vars":1,"clauses":[{"literals":[2]}]}"#;
    assert!(serde_json::from_str::<RenamableHorn>(json).is_err());
}

#[test]
fn test_renamable_horn_paper_example() {
    let problem = renamable_horn(3, &[&[1, 2], &[-1, 3], &[1, -2, -3]]);
    assert_eq!(
        BruteForce::new().find_all_witnesses(&problem).unwrap(),
        vec![vec![true, false, true]]
    );
}

#[test]
fn test_renamable_horn_infeasible() {
    // Under any flips of x1 and x2, one of the four sign patterns becomes positive.
    let problem = renamable_horn(3, &[&[1, 2], &[1, -2], &[-1, 2], &[-1, -2], &[1, 3]]);
    assert!(BruteForce::new().solve(&problem).unwrap().is_none());
}

#[test]
fn test_renamable_horn_evaluate_counts_distinct_literals() {
    // One positive literal, although it occurs twice.
    assert_eq!(
        renamable_horn(1, &[&[1, 1]])
            .evaluate(&vec![false])
            .unwrap(),
        Or(true)
    );
    // Exactly one of x1 and ¬x1 is positive under either flip.
    let tautology = renamable_horn(2, &[&[1, -1, 2]]);
    assert_eq!(tautology.evaluate(&vec![true, false]).unwrap(), Or(false));
    assert_eq!(tautology.evaluate(&vec![true, true]).unwrap(), Or(true));
    assert!(matches!(
        tautology.evaluate(&vec![true]),
        Err(EvaluationError::InvalidConfiguration(_))
    ));
}

#[test]
fn test_renamable_horn_serialization() {
    let problem = renamable_horn(2, &[&[1, -2], &[]]);
    let json = serde_json::to_string(&problem).unwrap();
    let restored: RenamableHorn = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.num_vars(), 2);
    assert_eq!(restored.clauses(), problem.clauses());
}
