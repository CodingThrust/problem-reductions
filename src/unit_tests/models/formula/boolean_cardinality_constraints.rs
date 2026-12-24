use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

fn paper_example() -> BooleanCardinalityConstraints {
    BooleanCardinalityConstraints::new(
        6,
        vec![vec![1, 2, 3, 4, 5, 6], vec![1, -2, 3]],
        vec![2, 0],
        vec![3, 1],
    )
}

#[test]
fn test_boolean_cardinality_constraints_creation() {
    let problem = paper_example();
    assert_eq!(problem.num_vars(), 6);
    assert_eq!(problem.num_constraints(), 2);
    assert_eq!(problem.num_literals(), 9);
    assert_eq!(
        problem.constraints().nth(1).unwrap(),
        (&[1, -2, 3][..], 0, 1)
    );
    assert_eq!(problem.dimensions(), [2; 6]);
}

#[test]
fn test_boolean_cardinality_constraints_rejects_invalid_instances() {
    let error = |literals: Vec<Vec<i64>>, lower: Vec<usize>, upper: Vec<usize>| {
        BooleanCardinalityConstraints::try_new(2, literals, lower, upper)
            .unwrap_err()
            .to_string()
    };
    for literal in [0, 3, -3, i64::MIN] {
        assert!(
            error(vec![vec![], vec![1, literal]], vec![0; 2], vec![1; 2]).contains("constraint 1")
        );
    }
    assert!(error(vec![vec![1]], vec![], vec![1]).contains("0 lower and 1 upper"));
    assert!(error(vec![vec![1]], vec![0], vec![1, 1]).contains("1 lower and 2 upper"));
    let json = r#"{"num_vars":1,"literals":[[2]],"lower_bounds":[0],"upper_bounds":[1]}"#;
    assert!(serde_json::from_str::<BooleanCardinalityConstraints>(json).is_err());
}

#[test]
#[should_panic(expected = "the variables are 1..=1")]
fn test_boolean_cardinality_constraints_new_panics_on_unknown_variable() {
    BooleanCardinalityConstraints::new(1, vec![vec![2]], vec![0], vec![1]);
}

#[test]
fn test_boolean_cardinality_constraints_evaluate() {
    let problem = paper_example();
    for (assignment, expected) in [
        ([true, true, false, true, false, false], true),
        // One true variable is below the first lower bound.
        ([false, true, false, false, false, false], false),
        // Four true variables are above the first upper bound.
        ([false, true, false, true, true, true], false),
        // x1 and x3 exceed the second upper bound.
        ([true, true, true, false, false, false], false),
    ] {
        assert_eq!(
            problem.evaluate(&assignment.to_vec()).unwrap(),
            Or(expected)
        );
    }
    assert!(matches!(
        problem.evaluate(&vec![true; 5]),
        Err(EvaluationError::InvalidConfiguration(_))
    ));
}

#[test]
fn test_boolean_cardinality_constraints_paper_example() {
    // The second constraint allows (x1, x2, x3) = 010, 000, 011 and 110. Then
    // 1, 0, 2 and 2 variables are true, and 4, 3, 4 and 4 ways to choose among
    // x4, x5, x6 reach a total of two or three: C(3,1)+C(3,2), C(3,2)+C(3,3),
    // C(3,0)+C(3,1) twice.
    let witnesses = BruteForce::new()
        .find_all_witnesses(&paper_example())
        .unwrap();
    assert_eq!(witnesses.len(), 6 + 4 + 4 + 4);
}

#[test]
fn test_boolean_cardinality_constraints_degenerate_bounds() {
    let count = |literals: Vec<i64>, lower, upper| {
        let problem =
            BooleanCardinalityConstraints::new(1, vec![literals], vec![lower], vec![upper]);
        BruteForce::new()
            .find_all_witnesses(&problem)
            .unwrap()
            .len()
    };
    // A repeated literal counts twice, and opposite literals exactly once.
    assert_eq!(count(vec![1, 1], 1, 1), 0);
    assert_eq!(count(vec![1, 1], 2, 9), 1);
    assert_eq!(count(vec![1, -1], 1, 1), 2);
    // Contradictory bounds, and a lower bound above the list length.
    assert_eq!(count(vec![1], 1, 0), 0);
    assert_eq!(count(vec![], 1, 1), 0);
    assert_eq!(count(vec![], 0, 0), 2);
}

#[test]
fn test_boolean_cardinality_constraints_serialization() {
    let problem = paper_example();
    let json = serde_json::to_string(&problem).unwrap();
    let restored: BooleanCardinalityConstraints = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.num_vars(), 6);
    assert!(restored.constraints().eq(problem.constraints()));
}
