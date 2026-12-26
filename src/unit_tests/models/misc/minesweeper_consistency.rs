use super::*;
use crate::solvers::{BruteForce, BruteForceProblem as _};

fn paper_example(center: usize) -> MinesweeperConsistency {
    MinesweeperConsistency::new(3, 3, vec![(0, 0, 1), (1, 1, center), (2, 2, 1)])
}

#[test]
fn test_minesweeper_consistency_creation() {
    let problem = paper_example(3);
    assert_eq!(problem.num_rows(), 3);
    assert_eq!(problem.num_cols(), 3);
    assert_eq!(problem.num_clues(), 3);
    assert_eq!(problem.num_unknown_cells(), 6);
    assert_eq!(problem.clues()[1], (1, 1, 3));
    assert_eq!(problem.dimensions(), [2; 6]);
}

#[test]
fn test_minesweeper_consistency_neighborhoods() {
    // Unknown cells: (0,1), (0,2), (1,0), (1,2), (2,0), (2,1).
    assert_eq!(
        paper_example(3).neighborhoods(),
        vec![
            (vec![0, 2], 1),
            (vec![0, 1, 2, 3, 4, 5], 3),
            (vec![3, 5], 1)
        ]
    );
    // Neighbors do not wrap around the grid's sides.
    let wide = MinesweeperConsistency::new(2, 4, vec![(1, 0, 0), (0, 3, 0)]);
    assert_eq!(
        wide.neighborhoods(),
        vec![(vec![0, 1, 3], 0), (vec![2, 4, 5], 0)]
    );
}

#[test]
fn test_minesweeper_consistency_rejects_invalid_instances() {
    let error = |rows, cols, clues| {
        MinesweeperConsistency::try_new(rows, cols, clues)
            .unwrap_err()
            .to_string()
    };
    assert!(error(2, 3, vec![(2, 0, 1)]).contains("(2, 0) lies outside the 2 by 3 grid"));
    assert!(error(2, 3, vec![(0, 3, 1)]).contains("(0, 3) lies outside"));
    assert!(error(2, 3, vec![(0, 0, 9)]).contains("counts 9 mines"));
    assert!(error(2, 3, vec![(0, 0, 1), (0, 0, 1)]).contains("two clues"));
    assert!(error(usize::MAX, 2, vec![]).contains("more cells than i64::MAX"));
    assert!(error(1 << 32, 1 << 31, vec![]).contains("more cells than i64::MAX"));
    assert!(MinesweeperConsistency::try_new(1 << 32, (1 << 31) - 1, vec![]).is_ok());
    let json = r#"{"num_rows":1,"num_cols":1,"clues":[[0,1,0]]}"#;
    assert!(serde_json::from_str::<MinesweeperConsistency>(json).is_err());
}

#[test]
#[should_panic(expected = "lies outside")]
fn test_minesweeper_consistency_new_panics_on_clue_outside_the_grid() {
    MinesweeperConsistency::new(0, 0, vec![(0, 0, 0)]);
}

#[test]
fn test_minesweeper_consistency_evaluate() {
    let problem = paper_example(3);
    for (mines, expected) in [
        ([true, true, false, true, false, false], true),
        // The center sees only two mines.
        ([true, false, false, true, false, false], false),
        // The first clue sees two mines.
        ([true, false, true, true, false, false], false),
    ] {
        assert_eq!(problem.evaluate(&mines.to_vec()).unwrap(), Or(expected));
    }
    assert!(matches!(
        problem.evaluate(&vec![true; 9]),
        Err(EvaluationError::InvalidConfiguration(_))
    ));
}

#[test]
fn test_minesweeper_consistency_paper_example() {
    let solver = BruteForce::new();
    // One of two cells at each corner clue, and one of the two remaining cells.
    assert_eq!(
        solver.find_all_witnesses(&paper_example(3)).unwrap().len(),
        8
    );
    assert!(solver.solve(&paper_example(1)).unwrap().is_none());
}

#[test]
fn test_minesweeper_consistency_degenerate_grids() {
    let count = |rows, cols, clues| {
        let problem = MinesweeperConsistency::new(rows, cols, clues);
        BruteForce::new()
            .find_all_witnesses(&problem)
            .unwrap()
            .len()
    };
    assert_eq!(count(0, 5, vec![]), 1);
    assert_eq!(count(1, 2, vec![]), 4);
    assert_eq!(count(1, 1, vec![(0, 0, 0)]), 1);
    // A clue above its number of unknown neighbors.
    assert_eq!(count(1, 2, vec![(0, 0, 2)]), 0);
}

#[test]
fn test_minesweeper_consistency_serialization() {
    let problem = paper_example(3);
    let json = serde_json::to_string(&problem).unwrap();
    let restored: MinesweeperConsistency = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.clues(), problem.clues());
    assert_eq!((restored.num_rows(), restored.num_cols()), (3, 3));
}
