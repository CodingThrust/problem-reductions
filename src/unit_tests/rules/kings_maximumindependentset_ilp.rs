use super::*;
use crate::rules::test_helpers::assert_bf_vs_ilp;
use crate::solvers::ILPSolver;
use crate::topology::Graph;
use crate::traits::Problem;
use crate::types::Max;

type KingsMis<W> = MaximumIndependentSet<KingsSubgraph, W>;

fn ilp_of<W>(source: &KingsMis<W>) -> ILP<bool>
where
    W: WeightElement + VariantParam,
    KingsMis<W>: ReduceTo<ILP<bool>>,
{
    ReduceTo::<ILP<bool>>::reduce_to(source)
        .unwrap()
        .target_problem()
        .clone()
}

/// The sites of a 3 x 4 grid selected by `mask`.
fn grid_subset(mask: u32) -> Vec<(i64, i64)> {
    (0..12)
        .filter(|site| mask >> site & 1 == 1)
        .map(|site| (site / 4, site % 4))
        .collect()
}

#[test]
fn test_maximumindependentset_to_ilp_closed_loop() {
    // Weights include zero and negative values, so an optimum need not be maximal.
    for mask in (0..1_u32 << 12).step_by(37) {
        let positions = grid_subset(mask);
        let weights = (0..positions.len())
            .map(|vertex| i64::try_from(vertex * 7 % 11).unwrap() - 3)
            .collect();
        let graph = KingsSubgraph::new(positions);
        let unit = MaximumIndependentSet::new(graph.clone(), vec![One; graph.num_vertices()]);
        assert_bf_vs_ilp(&unit, &ReduceTo::<ILP<bool>>::reduce_to(&unit).unwrap());
        let weighted = MaximumIndependentSet::new(graph, weights);
        assert_bf_vs_ilp(
            &weighted,
            &ReduceTo::<ILP<bool>>::reduce_to(&weighted).unwrap(),
        );
    }
}

#[test]
fn test_kings_blocks_are_the_edges_and_stay_within_bounds() {
    for mask in 0..1_u32 << 12 {
        let positions = grid_subset(mask);
        let graph = KingsSubgraph::new(positions.clone());
        let blocks = maximal_blocks(&positions);
        // A pair shares a block exactly when it is an edge, so the feasible binary
        // points are exactly the independent sets.
        for u in 0..positions.len() {
            for v in u + 1..positions.len() {
                let shared = blocks.iter().any(|b| b.contains(&u) && b.contains(&v));
                assert_eq!(shared, graph.has_edge(u, v), "{positions:?}");
            }
        }
        for (i, block) in blocks.iter().enumerate() {
            assert!((2..=4).contains(&block.len()));
            assert!(
                blocks
                    .iter()
                    .enumerate()
                    .all(|(j, other)| i == j || !block.iter().all(|v| other.contains(v))),
                "{positions:?}"
            );
        }
        assert!(blocks.len() <= 2 * positions.len());
        assert!(blocks.iter().map(Vec::len).sum::<usize>() <= 4 * positions.len());
    }
}

#[test]
fn test_kings_mis_to_ilp_structure() {
    let square = vec![(0, 0), (0, 1), (1, 0), (1, 1)];
    let ilp = ilp_of(&MaximumIndependentSet::new(
        KingsSubgraph::new(square),
        vec![5_i64, -2, 0, 7],
    ));
    assert_eq!(ilp.sense(), ObjectiveSense::Maximize);
    assert_eq!(ilp.constraints().len(), 1);
    assert_eq!(
        ilp.constraints()[0].terms(),
        &[(0, 1), (1, 1), (2, 1), (3, 1)]
    );

    // Isolated vertices and the empty graph need no constraint.
    for positions in [vec![], vec![(0, 0), (0, 2), (5, 5)]] {
        let count = positions.len();
        let source = MaximumIndependentSet::new(KingsSubgraph::new(positions), vec![One; count]);
        let ilp = ilp_of(&source);
        assert!(ilp.constraints().is_empty());
        assert_eq!(ilp.num_variables(), count);
        assert_bf_vs_ilp(&source, &ReduceTo::<ILP<bool>>::reduce_to(&source).unwrap());
    }
}

#[test]
fn test_kings_mis_to_ilp_extreme_and_repeated_positions() {
    // Repeated positions are adjacent to each other. The extreme coordinates have
    // block corners outside i64.
    for positions in [
        vec![(0, 0), (0, 0), (0, 1), (0, 2)],
        vec![
            (i64::MIN, i64::MIN),
            (i64::MIN + 1, i64::MIN),
            (i64::MAX, i64::MAX),
            (i64::MAX, i64::MAX - 1),
            (i64::MIN, i64::MAX),
        ],
    ] {
        let count = positions.len();
        let source = MaximumIndependentSet::new(KingsSubgraph::new(positions), vec![One; count]);
        assert_bf_vs_ilp(&source, &ReduceTo::<ILP<bool>>::reduce_to(&source).unwrap());
    }
}

#[test]
fn test_kings_mis_to_ilp_rejects_malformed_solutions() {
    let source = MaximumIndependentSet::new(
        KingsSubgraph::new(vec![(0, 0), (1, 1), (3, 3)]),
        vec![One; 3],
    );
    let reduction = ReduceTo::<ILP<bool>>::reduce_to(&source).unwrap();
    assert_eq!(
        reduction.extract_solution(&vec![0, 1, 1]).unwrap(),
        vec![false, true, true]
    );
    for malformed in [
        vec![0, 1],
        vec![0, 1, 1, 0],
        vec![0, 2, 1],
        vec![0, -1, 1],
        vec![1, 1, 0],
    ] {
        assert!(
            reduction.extract_solution(&malformed).is_err(),
            "{malformed:?}"
        );
    }
}

#[test]
fn test_kings_mis_registered_solver_uses_the_direct_rule() {
    // Both weight variants solve through the registry; the unit-disk route would
    // reject these coordinates because they are not exactly representable as f64.
    let far = crate::types::MAX_EXACT_F64_INTEGER + 1;
    let graph = KingsSubgraph::new(vec![(far, 0), (far, 1), (far, 2)]);
    let unit = MaximumIndependentSet::new(graph.clone(), vec![One; 3]);
    let weighted = MaximumIndependentSet::new(graph, vec![2_i64, 5, 2]);
    let solver = ILPSolver::new();
    let solution = solver.solve(&unit).unwrap();
    assert_eq!(unit.evaluate(&solution).unwrap(), Max(Some(2)));
    let solution = solver.solve(&weighted).unwrap();
    assert_eq!(weighted.evaluate(&solution).unwrap(), Max(Some(5)));
}
