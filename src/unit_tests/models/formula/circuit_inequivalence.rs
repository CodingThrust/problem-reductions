use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

/// `x1 AND (x2 OR x3)` against `(x1 AND x2) OR (a AND b)` for the given gate.
fn against_distributed(gate: (i64, i64)) -> CircuitInequivalence {
    CircuitInequivalence::new(
        3,
        vec![(-2, -3), (1, -4)],
        5,
        vec![(1, 2), gate, (-4, -5)],
        -6,
    )
}

#[test]
fn test_circuit_inequivalence_creation() {
    let problem = against_distributed((2, 3));
    assert_eq!(problem.num_inputs(), 3);
    assert_eq!(problem.num_gates(), 5);
    assert_eq!(problem.graphs()[0], (&[(-2, -3), (1, -4)][..], 5));
    assert_eq!(problem.graphs()[1].1, -6);
    assert_eq!(problem.dimensions(), [2, 2, 2]);
}

#[test]
fn test_circuit_inequivalence_rejects_unavailable_nodes() {
    let error = |inputs, left, left_output, right, right_output| {
        CircuitInequivalence::try_new(inputs, left, left_output, right, right_output)
            .unwrap_err()
            .to_string()
    };
    for literal in [0, 3, -3, i64::MIN] {
        assert!(error(2, vec![(literal, 1)], 1, vec![], 1).contains("left gate 0"));
        assert!(error(2, vec![], literal, vec![], 1).contains("left output"));
        assert!(error(2, vec![], 1, vec![], literal).contains("right output"));
    }
    // A gate may not use itself or a later gate.
    assert!(error(2, vec![], 1, vec![(1, 2), (3, 4)], 1).contains("right gate 1"));
    let too_many = usize::try_from(i64::MAX).unwrap() + 1;
    assert!(
        error(too_many, vec![], 1, vec![], 1).contains("left graph has more nodes than i64::MAX")
    );
    assert!(error(usize::MAX, vec![], 1, vec![], 1).contains("more nodes"));
    // Without inputs there is no node for an output.
    assert!(error(0, vec![], 1, vec![], 1).contains("left output"));
    let json = r#"{"num_inputs":1,"left_gates":[[1,2]],"left_output":1,"right_gates":[],"right_output":1}"#;
    assert!(serde_json::from_str::<CircuitInequivalence>(json).is_err());
}

#[test]
#[should_panic(expected = "right output refers to 2")]
fn test_circuit_inequivalence_new_panics_on_unknown_output() {
    CircuitInequivalence::new(1, vec![], 1, vec![], 2);
}

#[test]
fn test_circuit_inequivalence_evaluate() {
    let problem = against_distributed((2, 3));
    let expected = |x: [bool; 3]| (x[0] && (x[1] || x[2])) != (x[0] && x[1] || x[1] && x[2]);
    for mask in 0..8 {
        let x = [0, 1, 2].map(|i| (mask >> i) & 1 == 1);
        assert_eq!(problem.evaluate(&x.to_vec()).unwrap(), Or(expected(x)));
    }
    assert!(matches!(
        problem.evaluate(&vec![true; 2]),
        Err(EvaluationError::InvalidConfiguration(_))
    ));
}

#[test]
fn test_circuit_inequivalence_paper_example() {
    let solver = BruteForce::new();
    assert_eq!(
        solver
            .find_all_witnesses(&against_distributed((2, 3)))
            .unwrap(),
        vec![vec![false, true, true], vec![true, false, true]]
    );
    // The distributive law makes the circuits equivalent.
    assert!(
        solver
            .solve(&against_distributed((1, 3)))
            .unwrap()
            .is_none()
    );
}

#[test]
fn test_circuit_inequivalence_without_gates() {
    let count = |left, right| {
        let problem = CircuitInequivalence::new(2, vec![], left, vec![], right);
        BruteForce::new()
            .find_all_witnesses(&problem)
            .unwrap()
            .len()
    };
    assert_eq!(count(1, 1), 0);
    assert_eq!(count(1, -1), 4);
    assert_eq!(count(1, 2), 2);
}

#[test]
fn test_circuit_inequivalence_serialization() {
    let problem = against_distributed((2, 3));
    let json = serde_json::to_string(&problem).unwrap();
    let restored: CircuitInequivalence = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.num_inputs(), 3);
    assert_eq!(restored.graphs(), problem.graphs());
}
