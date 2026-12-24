use super::*;
use crate::rules::test_helpers::assert_independent_sets_are_source_solutions as check;

#[test]
fn test_squaretiling_to_maximumindependentset_closed_loop() {
    let checkerboard = vec![(0, 1, 1, 0), (1, 0, 0, 1)];
    assert!(check(&SquareTiling::new(2, checkerboard.clone(), 2)));
    assert!(check(&SquareTiling::new(2, checkerboard, 3)));
    // One tile that matches only vertically, only horizontally, or trivially.
    assert!(!check(&SquareTiling::new(2, vec![(0, 0, 0, 1)], 2)));
    assert!(!check(&SquareTiling::new(2, vec![(0, 0, 1, 0)], 2)));
    assert!(check(&SquareTiling::new(2, vec![(0, 0, 1, 1)], 1)));
}

#[test]
fn test_squaretiling_to_maximumindependentset_small_tile_sets() {
    let tile = |code: usize| (code & 1, code >> 1 & 1, code >> 2 & 1, code >> 3 & 1);
    for first in 0..16 {
        for second in first..16 {
            for third in [0, 5, 10, 15] {
                let tiles = vec![tile(first), tile(second), tile(third)];
                check(&SquareTiling::new(2, tiles, 2));
            }
        }
    }
}

#[test]
fn test_squaretiling_to_maximumindependentset_rejects_overflowing_boards() {
    let source = SquareTiling::new(1, vec![(0, 0, 0, 0)], usize::MAX);
    assert!(matches!(
        source.reduce_to(),
        Err(crate::rules::ReductionError::IntegerOverflow { .. })
    ));
}
