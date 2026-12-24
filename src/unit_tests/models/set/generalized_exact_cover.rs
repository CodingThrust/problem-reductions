use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

fn paper_example() -> GeneralizedExactCover {
    GeneralizedExactCover::new(
        3,
        1,
        vec![vec![0, 3], vec![1, 2], vec![0, 1], vec![2, 3], vec![1]],
    )
}

#[test]
fn test_generalized_exact_cover_creation() {
    let problem = GeneralizedExactCover::new(2, 1, vec![vec![2, 0], vec![]]);
    assert_eq!(problem.num_primary_columns(), 2);
    assert_eq!(problem.num_secondary_columns(), 1);
    assert_eq!(problem.num_rows(), 2);
    assert_eq!(problem.num_entries(), 2);
    assert_eq!(problem.rows(), [vec![0, 2], vec![]]);
    assert_eq!(problem.dimensions(), [2, 2]);
}

#[test]
fn test_generalized_exact_cover_rejects_invalid_instances() {
    let error = |primary, secondary, rows| {
        GeneralizedExactCover::try_new(primary, secondary, rows)
            .unwrap_err()
            .to_string()
    };
    assert!(error(2, 1, vec![vec![0], vec![1, 1]]).contains("row 1 contains a repeated column"));
    assert!(error(2, 1, vec![vec![0, 3]]).contains("column 3 outside 0..3"));
    assert!(error(usize::MAX, 1, vec![]).contains("overflow"));
    let json = r#"{"num_primary_columns":1,"num_secondary_columns":0,"rows":[[1]]}"#;
    assert!(serde_json::from_str::<GeneralizedExactCover>(json).is_err());
}

#[test]
#[should_panic(expected = "repeated column")]
fn test_generalized_exact_cover_new_panics_on_repeated_column() {
    GeneralizedExactCover::new(1, 0, vec![vec![0, 0]]);
}

#[test]
fn test_generalized_exact_cover_paper_example() {
    let problem = paper_example();
    assert_eq!(
        BruteForce::new().find_all_witnesses(&problem).unwrap(),
        vec![
            vec![false, false, true, true, false],
            vec![true, true, false, false, false],
        ]
    );
}

#[test]
fn test_generalized_exact_cover_evaluate() {
    let problem = paper_example();
    for (selection, expected) in [
        ([true, true, false, false, false], true),
        // Column 2 is left uncovered.
        ([true, false, false, false, true], false),
        // Primary column 1 is covered twice.
        ([false, true, true, false, false], false),
        // Each primary column is covered once, but secondary column 3 twice.
        ([true, false, false, true, true], false),
    ] {
        assert_eq!(problem.evaluate(&selection.to_vec()).unwrap(), Or(expected));
    }
    assert!(matches!(
        problem.evaluate(&vec![true; 4]),
        Err(EvaluationError::InvalidConfiguration(_))
    ));
}

#[test]
fn test_generalized_exact_cover_degenerate_instances() {
    // Secondary columns may stay uncovered, and an empty row is always optional.
    let optional = GeneralizedExactCover::new(0, 1, vec![vec![]]);
    assert_eq!(
        BruteForce::new()
            .find_all_witnesses(&optional)
            .unwrap()
            .len(),
        2
    );
    let uncoverable = GeneralizedExactCover::new(1, 0, vec![vec![]]);
    assert!(BruteForce::new().solve(&uncoverable).unwrap().is_none());
}

#[test]
fn test_generalized_exact_cover_serialization() {
    let problem = paper_example();
    let json = serde_json::to_string(&problem).unwrap();
    let restored: GeneralizedExactCover = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.rows(), problem.rows());
    assert_eq!(restored.num_primary_columns(), 3);
    assert_eq!(restored.num_secondary_columns(), 1);
}
