use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

#[test]
fn test_maximum_2x2_square_packing_creation() {
    let problem = canonical_example();
    assert_eq!((problem.num_rows(), problem.num_cols()), (3, 5));
    assert_eq!(problem.num_positions(), 8);
    assert_eq!(
        problem.legal_squares(),
        vec![(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (1, 3)]
    );
    assert_eq!(problem.num_legal_squares(), 6);
    assert_eq!(problem.dimensions(), vec![2; 8]);
    assert_eq!(<Maximum2x2SquarePacking as Problem>::variant(), vec![]);
    assert_eq!(
        problem.parameters().get("num_legal_squares"),
        Some(6),
        "{:?}",
        problem.parameters()
    );

    // Bitmaps without a 2 x 2 block have no positions.
    for grid in [
        vec![],
        vec![vec![]],
        vec![vec![true; 5]],
        vec![vec![true]; 4],
    ] {
        let problem = Maximum2x2SquarePacking::new(grid);
        assert_eq!(problem.num_positions(), 0);
        assert_eq!(problem.evaluate(&vec![]).unwrap(), Max(Some(0)));
    }
}

#[test]
fn test_maximum_2x2_square_packing_evaluate() {
    let problem = canonical_example();
    let select = |indices: &[usize]| {
        let mut solution = vec![false; 8];
        for &index in indices {
            solution[index] = true;
        }
        problem.evaluate(&solution).unwrap()
    };
    assert_eq!(select(&[]), Max(Some(0)));
    assert_eq!(select(&[0, 6]), Max(Some(2)));
    assert_eq!(select(&[0, 7]), Max(Some(2)));
    // Squares two columns apart in one row are disjoint.
    assert_eq!(select(&[0, 2]), Max(Some(2)));
    // A missing cell, and overlaps across, down, diagonally and anti-diagonally.
    for infeasible in [&[3][..], &[4], &[0, 1], &[1, 5], &[1, 6], &[2, 6], &[0, 5]] {
        assert_eq!(select(infeasible), Max(None), "{infeasible:?}");
    }
    for length in [7, 9] {
        assert!(matches!(
            problem.evaluate(&vec![false; length]),
            Err(EvaluationError::InvalidConfiguration(_))
        ));
    }
}

#[test]
fn test_maximum_2x2_square_packing_solver() {
    let problem = canonical_example();
    let solution = BruteForce::new().solve(&problem).unwrap().unwrap();
    assert_eq!(problem.evaluate(&solution).unwrap(), Max(Some(2)));
    // The optimal pairs of positions: {5, 7}, {1, 7}, {0, 7}, {0, 6} and {0, 2}.
    let mut pairs: Vec<Vec<usize>> = BruteForce::new()
        .find_all_witnesses(&problem)
        .unwrap()
        .iter()
        .map(|w| (0..8).filter(|&i| w[i]).collect())
        .collect();
    pairs.sort();
    assert_eq!(
        pairs,
        vec![vec![0, 2], vec![0, 6], vec![0, 7], vec![1, 7], vec![5, 7]]
    );

    // A full 4 x 4 board holds four squares and nothing else.
    let full = Maximum2x2SquarePacking::new(vec![vec![true; 4]; 4]);
    let witnesses = BruteForce::new().find_all_witnesses(&full).unwrap();
    assert_eq!(
        witnesses,
        vec![vec![
            true, false, true, false, false, false, true, false, true
        ]]
    );
}

#[test]
fn test_maximum_2x2_square_packing_serialization() {
    let problem = canonical_example();
    let json = serde_json::to_value(&problem).unwrap();
    assert_eq!(json, serde_json::json!({ "grid": problem.grid() }));
    let back: Maximum2x2SquarePacking = serde_json::from_value(json).unwrap();
    assert_eq!(back.grid(), problem.grid());

    for invalid in [
        serde_json::json!({ "grid": [[true, true], [true]] }),
        serde_json::json!({ "grid": [[true]], "extra": 1 }),
        serde_json::json!({}),
    ] {
        assert!(serde_json::from_value::<Maximum2x2SquarePacking>(invalid).is_err());
    }
    let error = Maximum2x2SquarePacking::try_new(vec![vec![true], vec![]]).unwrap_err();
    assert!(
        error.to_string().contains("row 1 has 0 cells, expected 1"),
        "{error}"
    );
}

#[test]
fn test_maximum_2x2_square_packing_paper_example() {
    let problem = canonical_example();
    let solution = vec![true, false, false, false, false, false, true, false];
    assert_eq!(problem.evaluate(&solution).unwrap(), Max(Some(2)));
    // 13 available cells cannot hold three squares, since rows 0-1 and rows 1-2 share row 1.
    let best = BruteForce::new().solve(&problem).unwrap().unwrap();
    assert_eq!(problem.evaluate(&best).unwrap(), Max(Some(2)));
}
