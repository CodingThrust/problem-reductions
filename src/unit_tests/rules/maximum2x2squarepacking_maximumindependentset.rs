use super::*;
use crate::models::misc::maximum_2x2_square_packing::canonical_example;
use crate::rules::AggregateReductionResult;
use crate::solvers::BruteForce;
use crate::traits::Problem;
use crate::types::Max;

fn reduce(source: &Maximum2x2SquarePacking) -> ReductionSquarePackingToKingsMIS {
    ReduceTo::<MaximumIndependentSet<KingsSubgraph, One>>::reduce_to(source).unwrap()
}

/// The 3 x 4 bitmap whose cell `(r, c)` is bit `4r + c` of `mask`.
fn bitmap(mask: u32) -> Maximum2x2SquarePacking {
    Maximum2x2SquarePacking::new(
        (0..3)
            .map(|row| (0..4).map(|col| mask >> (4 * row + col) & 1 == 1).collect())
            .collect(),
    )
}

#[test]
fn test_maximum2x2squarepacking_to_maximumindependentset_closed_loop() {
    for mask in 0..1_u32 << 12 {
        let source = bitmap(mask);
        let reduction = reduce(&source);
        let target = ReductionResult::target_problem(&reduction);
        assert_eq!(target.num_vertices(), source.num_legal_squares());
        assert!(target.num_edges() <= 4 * source.num_legal_squares());

        let optimum = source
            .evaluate(&BruteForce::new().solve(&source).unwrap().unwrap())
            .unwrap();
        let witnesses = BruteForce::new().find_all_witnesses(target).unwrap();
        for witness in &witnesses {
            let value = target.evaluate(witness).unwrap();
            assert_eq!(reduction.extract_value(value), optimum, "{mask:#x}");
            let packing = reduction.extract_solution(witness).unwrap();
            assert_eq!(source.evaluate(&packing).unwrap(), optimum, "{mask:#x}");
        }
        // The map is a bijection, so the optimal witnesses are equal in number.
        assert_eq!(
            witnesses.len(),
            BruteForce::new().find_all_witnesses(&source).unwrap().len()
        );
    }
}

#[test]
fn test_maximum2x2squarepacking_to_maximumindependentset_structure() {
    let source = canonical_example();
    let reduction = reduce(&source);
    let target = ReductionResult::target_problem(&reduction);
    assert_eq!(
        target.graph().positions(),
        &[(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (1, 3)]
    );
    assert_eq!(target.num_edges(), 10);
    assert_eq!(
        reduction
            .extract_solution(&vec![true, false, false, false, true, false])
            .unwrap(),
        vec![true, false, false, false, false, false, true, false]
    );

    // The full 3 x 4 board: six sites, eleven conflicts.
    let full = reduce(&bitmap(0xfff));
    assert_eq!(ReductionResult::target_problem(&full).num_edges(), 11);

    // No positions: an empty target and an empty packing.
    let thin = Maximum2x2SquarePacking::new(vec![vec![true; 6]]);
    let reduction = reduce(&thin);
    assert_eq!(
        ReductionResult::target_problem(&reduction).num_vertices(),
        0
    );
    assert_eq!(
        reduction.extract_solution(&vec![]).unwrap(),
        Vec::<bool>::new()
    );
    assert_eq!(reduction.extract_value(Max(Some(0))), Max(Some(0)));
}

#[test]
fn test_maximum2x2squarepacking_to_maximumindependentset_rejects_malformed_solutions() {
    let reduction = reduce(&canonical_example());
    for malformed in [
        vec![true, false, false, false, true],
        vec![true, false, false, false, true, false, false],
        vec![true, true, false, false, false, false],
    ] {
        assert!(
            reduction.extract_solution(&malformed).is_err(),
            "{malformed:?}"
        );
    }
}

#[test]
fn test_maximum2x2squarepacking_solves_through_kings_ilp() {
    let source = Maximum2x2SquarePacking::new(vec![vec![true; 6]; 5]);
    let solution = crate::solvers::ILPSolver::new().solve(&source).unwrap();
    assert_eq!(source.evaluate(&solution).unwrap(), Max(Some(6)));
}
