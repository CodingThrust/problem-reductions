use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

type Conflict = (usize, usize, usize, usize);

fn paper_example() -> BinaryConstraintSatisfaction<KN> {
    BinaryConstraintSatisfaction::new(
        vec![2, 4, 3],
        vec![
            (0, 0, 1, 0),
            (0, 0, 1, 1),
            (1, 2, 2, 0),
            (1, 2, 2, 2),
            (0, 0, 2, 1),
        ],
    )
}

fn error<K: KValue>(domain_sizes: &[usize], conflicts: &[Conflict]) -> String {
    BinaryConstraintSatisfaction::<K>::try_new(domain_sizes.to_vec(), conflicts.to_vec())
        .err()
        .expect("the instance is invalid")
        .to_string()
}

#[test]
fn test_binary_constraint_satisfaction_creation() {
    let problem = paper_example();
    assert_eq!(problem.num_variables(), 3);
    assert_eq!(problem.num_values(), 9);
    assert_eq!(problem.num_conflicts(), 5);
    assert_eq!(problem.domain_sizes(), [2, 4, 3]);
    assert_eq!(problem.conflicts()[2], (1, 2, 2, 0));
    assert_eq!(problem.dimensions(), [2, 4, 3]);
}

#[test]
fn test_binary_constraint_satisfaction_rejects_invalid_instances() {
    assert!(error::<KN>(&[1, 0], &[]).contains("variable 1 has an empty domain"));
    assert!(error::<KN>(&[usize::MAX, 1], &[]).contains("overflow"));
    assert!(error::<KN>(&[2, 2], &[(1, 0, 1, 1)]).contains("names variable 1 twice"));
    assert!(error::<KN>(&[2, 2], &[(0, 0, 2, 0)]).contains("value 0 of variable 2"));
    assert!(error::<KN>(&[2, 2], &[(0, 2, 1, 0)]).contains("value 2 of variable 0"));
}

#[test]
fn test_binary_constraint_satisfaction_enforces_domain_bound() {
    assert!(error::<K3>(&[3, 4], &[]).contains("at most 3"));
    assert!(error::<K2>(&[2, 3], &[]).contains("at most 2"));
    let json = r#"{"domain_sizes":[3],"conflicts":[]}"#;
    assert!(serde_json::from_str::<BinaryConstraintSatisfaction<K3>>(json).is_ok());
    assert!(serde_json::from_str::<BinaryConstraintSatisfaction<K2>>(json).is_err());
}

#[test]
#[should_panic(expected = "empty domain")]
fn test_binary_constraint_satisfaction_new_panics_on_empty_domain() {
    BinaryConstraintSatisfaction::<KN>::new(vec![0], vec![]);
}

#[test]
fn test_binary_constraint_satisfaction_evaluate() {
    let problem = paper_example();
    assert_eq!(problem.evaluate(&vec![0, 3, 0]).unwrap(), Or(true));
    // Violates (0, 0, 1, 1).
    assert_eq!(problem.evaluate(&vec![0, 1, 0]).unwrap(), Or(false));
    for malformed in [vec![0, 3], vec![0, 3, 0, 0], vec![0, 4, 0]] {
        assert!(matches!(
            problem.evaluate(&malformed),
            Err(EvaluationError::InvalidConfiguration(_))
        ));
    }
}

#[test]
fn test_binary_constraint_satisfaction_paper_example() {
    let problem = paper_example();
    let witnesses = BruteForce::new().find_all_witnesses(&problem).unwrap();
    // With x0 = 0: x1 is 2 or 3 and x2 is 0 or 2, but x1 = 2 excludes both.
    let with_zero: Vec<_> = witnesses.iter().filter(|values| values[0] == 0).collect();
    assert_eq!(with_zero, [&vec![0, 3, 0], &vec![0, 3, 2]]);
    // With x0 = 1 only the two conflicts between x1 = 2 and x2 remain.
    assert_eq!(witnesses.len(), 2 + 10);
}

#[test]
fn test_binary_constraint_satisfaction_models_coloring() {
    // Equal colors conflict on every edge of a triangle.
    let triangle = |colors: usize| {
        let conflicts = [(0, 1), (0, 2), (1, 2)]
            .into_iter()
            .flat_map(|(u, v)| (0..colors).map(move |c| (u, c, v, c)))
            .collect();
        BinaryConstraintSatisfaction::<KN>::new(vec![colors; 3], conflicts)
    };
    let solver = BruteForce::new();
    assert!(solver.solve(&triangle(2)).unwrap().is_none());
    assert_eq!(solver.find_all_witnesses(&triangle(3)).unwrap().len(), 6);
}

#[test]
fn test_binary_constraint_satisfaction_serialization() {
    let problem = paper_example();
    let json = serde_json::to_string(&problem).unwrap();
    let restored: BinaryConstraintSatisfaction<KN> = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.domain_sizes(), problem.domain_sizes());
    assert_eq!(restored.conflicts(), problem.conflicts());
}
