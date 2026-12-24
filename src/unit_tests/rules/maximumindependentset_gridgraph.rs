use super::*;
use crate::models::graph::MaximumIndependentSet;
use crate::rules::unitdiskmapping::ksg;
use crate::solvers::BruteForce;
use crate::topology::{Graph, KingsSubgraph, SimpleGraph};
use crate::types::One;

#[test]
fn test_map_unweighted_produces_uniform_weights() {
    // Triangle graph
    let result = ksg::map_unweighted(3, &[(0, 1), (1, 2), (0, 2)]).unwrap();
    assert!(
        result.node_weights.iter().all(|&w| w == 1),
        "map_unweighted triangle should produce uniform weights, got: {:?}",
        result.node_weights
    );

    // Path graph
    let result2 = ksg::map_unweighted(3, &[(0, 1), (1, 2)]).unwrap();
    assert!(
        result2.node_weights.iter().all(|&w| w == 1),
        "map_unweighted path should produce uniform weights, got: {:?}",
        result2.node_weights
    );

    // Cycle-5
    let result3 = ksg::map_unweighted(5, &[(0, 1), (1, 2), (2, 3), (3, 4), (0, 4)]).unwrap();
    assert!(
        result3.node_weights.iter().all(|&w| w == 1),
        "map_unweighted cycle5 should produce uniform weights, got: {:?}",
        result3.node_weights
    );
}

#[test]
fn test_mis_simple_one_to_kings_one_is_deterministic_on_large_graph() {
    // Regression for #1061: `pred reduce` output was non-deterministic because the
    // greedy path decomposition used an unseeded thread RNG for tie-breaking and
    // the adjacency list used HashSet iteration order. A 64-vertex graph matches
    // the reporter's scenario (10x10 kings, p=0.3) and forces the Auto path to
    // pick the Greedy branch (>30 vertices).
    let n = 64;
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for r in 0..8 {
        for c in 0..8 {
            let v = r * 8 + c;
            if c + 1 < 8 {
                edges.push((v, r * 8 + c + 1));
            }
            if r + 1 < 8 {
                edges.push((v, (r + 1) * 8 + c));
            }
            if r + 1 < 8 && c + 1 < 8 {
                edges.push((v, (r + 1) * 8 + c + 1));
            }
        }
    }

    let problem = MaximumIndependentSet::new(SimpleGraph::new(n, edges), vec![One; n]);

    let first = ReduceTo::<MaximumIndependentSet<KingsSubgraph, One>>::reduce_to(&problem)
        .expect("reduction should succeed");
    let baseline_atoms = first.target_problem().graph().num_vertices();
    let baseline_edges = first.target_problem().graph().edges().len();

    for _ in 0..3 {
        let again = ReduceTo::<MaximumIndependentSet<KingsSubgraph, One>>::reduce_to(&problem)
            .expect("reduction should succeed");
        assert_eq!(
            again.target_problem().graph().num_vertices(),
            baseline_atoms,
        );
        assert_eq!(again.target_problem().graph().edges().len(), baseline_edges);
    }
}

#[test]
fn test_mis_simple_one_to_kings_one_closed_loop() {
    // Path graph: 0-1-2-3-4 (MIS = 3: select vertices 0, 2, 4)
    let problem = MaximumIndependentSet::new(
        SimpleGraph::new(5, vec![(0, 1), (1, 2), (2, 3), (3, 4)]),
        vec![One; 5],
    );
    let result = ReduceTo::<MaximumIndependentSet<KingsSubgraph, One>>::reduce_to(&problem)
        .expect("reduction should succeed");
    let target = result.target_problem();
    assert!(target.graph().num_vertices() > 5);

    let solver = BruteForce::new();
    let grid_solutions = solver.find_all_witnesses(target).unwrap();
    assert!(!grid_solutions.is_empty());

    let original_solution = result.extract_solution(&grid_solutions[0]).unwrap();
    assert_eq!(original_solution.len(), 5);
    let size: usize = original_solution
        .iter()
        .filter(|&&selected| selected)
        .count();
    assert_eq!(size, 3, "Max IS in path of 5 should be 3");
}

#[test]
fn test_mis_simple_one_to_kings_one_all_four_vertex_graphs() {
    use crate::test_unitdiskmapping_algorithms::common::{
        is_independent_set, solve_mis, solve_mis_config,
    };

    let possible_edges = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    for mask in 0..(1_usize << possible_edges.len()) {
        let edges = possible_edges
            .iter()
            .enumerate()
            .filter(|(index, _)| mask & (1 << index) != 0)
            .map(|(_, &edge)| edge)
            .collect::<Vec<_>>();
        let source = MaximumIndependentSet::new(SimpleGraph::new(4, edges.clone()), vec![One; 4]);
        let reduction =
            ReduceTo::<MaximumIndependentSet<KingsSubgraph, One>>::reduce_to(&source).unwrap();
        let target = reduction.target_problem();
        let target_solution =
            solve_mis_config(target.graph().num_vertices(), &target.graph().edges());
        let target_solution = crate::config::config_to_bits(&target_solution);
        let source_solution = reduction.extract_solution(&target_solution).unwrap();

        assert!(
            is_independent_set(&edges, &crate::config::bits_to_config(&source_solution),),
            "graph mask {mask:#08b} extracted a non-independent set"
        );
        assert_eq!(
            source_solution.iter().filter(|&&value| value).count(),
            solve_mis(4, &edges),
            "graph mask {mask:#08b} did not preserve the optimum"
        );
    }
}

/// Solve MIS on a King's graph exactly. The 2x2 blocks are its maximal cliques, so
/// one row per block is much stronger than one row per edge.
fn solve_kings_mis(target: &MaximumIndependentSet<KingsSubgraph, One>) -> Vec<bool> {
    use crate::models::algebraic::{ILP, LinearConstraint, ObjectiveSense};
    use std::collections::BTreeMap;

    let positions = target.graph().positions();
    let mut blocks = BTreeMap::<(i64, i64), Vec<(usize, i64)>>::new();
    for (vertex, &(row, column)) in positions.iter().enumerate() {
        for corner in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            blocks
                .entry((row - corner.0, column - corner.1))
                .or_default()
                .push((vertex, 1));
        }
    }
    let ilp = ILP::<bool>::new(
        positions.len(),
        blocks
            .into_values()
            .map(|block| LinearConstraint::le(block, 1))
            .collect(),
        (0..positions.len()).map(|vertex| (vertex, 1)).collect(),
        ObjectiveSense::Maximize,
    )
    .unwrap();
    crate::solvers::ILPSolver::new()
        .solve(&ilp)
        .unwrap()
        .iter()
        .map(|&value| value == 1)
        .collect()
}

#[test]
fn test_mis_simple_one_to_kings_one_accepts_every_vertex_order() {
    use crate::rules::AggregateReductionResult;
    use crate::traits::Problem;

    // A 5-cycle with a chord and an isolated vertex: optimum 3.
    let edges = vec![(0, 1), (1, 2), (2, 3), (3, 4), (0, 4), (1, 3)];
    let source = MaximumIndependentSet::new(SimpleGraph::new(6, edges), vec![One; 6]);
    let optimum = BruteForce::new().solve(&source).unwrap().unwrap();
    let optimum = source.evaluate(&optimum).unwrap();
    for order in [
        [0, 1, 2, 3, 4, 5],
        [5, 4, 3, 2, 1, 0],
        [2, 0, 5, 3, 1, 4],
        [4, 1, 0, 3, 5, 2],
    ] {
        let reduction = ReductionISSimpleOneToGridOne::with_order(&source, &order).unwrap();
        let target = ReductionResult::target_problem(&reduction);
        let solution = solve_kings_mis(target);
        let value = target.evaluate(&solution).unwrap();
        assert_eq!(reduction.extract_value(value), optimum, "{order:?}");
        let extracted = reduction.extract_solution(&solution).unwrap();
        assert_eq!(source.evaluate(&extracted).unwrap(), optimum, "{order:?}");
        assert!(target.num_vertices() <= 5 * 6 * 6 && target.num_edges() <= 11 * 6 * 6);
    }
    assert_eq!(
        ReductionISSimpleOneToGridOne::with_order(&source, &[0, 1, 2, 3, 4, 5])
            .unwrap()
            .extract_value(crate::types::Max(None)),
        crate::types::Max(None)
    );
}

#[test]
fn test_mis_simple_one_to_kings_one_rejects_invalid_orders() {
    let source = MaximumIndependentSet::new(SimpleGraph::new(3, vec![(0, 1)]), vec![One; 3]);
    let empty = MaximumIndependentSet::new(SimpleGraph::new(0, vec![]), vec![]);
    for (source, order) in [
        (&source, &[][..]),
        (&source, &[0, 1]),
        (&source, &[0, 1, 1]),
        (&source, &[0, 1, 3]),
        (&source, &[0, 1, 2, 0]),
        (&empty, &[0]),
    ] {
        assert!(matches!(
            ReductionISSimpleOneToGridOne::with_order(source, order),
            Err(crate::rules::ReductionError::InvalidTarget { .. })
        ));
    }
}

#[test]
fn test_mis_simple_one_to_kings_one_empty_graph() {
    use crate::rules::AggregateReductionResult;
    use crate::types::Max;

    let source = MaximumIndependentSet::new(SimpleGraph::new(0, vec![]), vec![]);
    let reduction =
        ReduceTo::<MaximumIndependentSet<KingsSubgraph, One>>::reduce_to(&source).unwrap();
    assert_eq!(
        ReductionResult::target_problem(&reduction).num_vertices(),
        0
    );
    assert_eq!(
        reduction.extract_solution(&vec![]).unwrap(),
        Vec::<bool>::new()
    );
    assert!(reduction.extract_solution(&vec![true]).is_err());
    assert_eq!(reduction.extract_value(Max(Some(0))), Max(Some(0)));
}

/// Reduce along the shortest registered path to MIS/KingsSubgraph/One, solve the
/// King's graph, and recover the completed source result through the library.
/// Returns the path's problem names and the source evaluation, if feasible.
fn solve_through_kings<S>(source: &S) -> (Vec<String>, Option<String>)
where
    S: crate::traits::Problem + 'static,
    S: crate::registry::DynProblem,
{
    use crate::rules::ReductionGraph;
    use crate::solvers::SolveOutcome;
    use crate::traits::Problem;

    type Target = MaximumIndependentSet<KingsSubgraph, One>;
    let graph = ReductionGraph::new();
    let path = graph
        .find_paths_up_to(
            S::NAME,
            &ReductionGraph::variant_to_map(&S::variant()),
            Target::NAME,
            &ReductionGraph::variant_to_map(&Target::variant()),
            200,
        )
        .into_iter()
        .min_by_key(|path| path.steps.len())
        .expect("a composed path must exist");
    let chain = graph.reduce_along_path(&path, source).unwrap().unwrap();
    assert!(chain.has_value_mapping());
    let target: &Target = chain.target_problem();
    let solution = solve_kings_mis(target);
    let outcome = SolveOutcome::Optimal {
        evaluation: target.evaluate(&solution).unwrap().to_string(),
        solution: serde_json::to_value(solution).unwrap(),
    };
    let names = path.steps.iter().map(|step| step.name.clone()).collect();
    match chain.extract_result(source, &outcome).unwrap() {
        SolveOutcome::Optimal { evaluation, .. } => (names, Some(evaluation)),
        SolveOutcome::Infeasible => (names, None),
    }
}

#[test]
fn test_sources_solve_through_kings_one_by_composition() {
    use crate::models::formula::{CNFClause, Maximum2Satisfiability, Planar3Satisfiability};
    use crate::models::graph::KColoring;
    use crate::models::misc::{Partition, SquareTiling, SubsetSum};
    use crate::variant::KN;

    let yes = Some("Or(true)".to_string());
    let cnf = |clauses: &[&[i64]]| clauses.iter().map(|c| CNFClause::new(c.to_vec())).collect();

    let (path, value) = solve_through_kings(&Maximum2Satisfiability::new(
        2,
        cnf(&[&[1, 2], &[1, -2], &[-1, 2], &[-1, -2]]),
    ));
    assert_eq!(value.as_deref(), Some("Max(3)"));
    assert_eq!(path.len(), 3);
    let (_, value) = solve_through_kings(&Maximum2Satisfiability::new(1, vec![]));
    assert_eq!(value.as_deref(), Some("Max(0)"));

    let cycle = |n: usize, k| {
        KColoring::<KN, _>::with_k(
            SimpleGraph::new(n, (0..n).map(|v| (v, (v + 1) % n)).collect()),
            k,
        )
    };
    let (path, value) = solve_through_kings(&cycle(4, 2));
    assert_eq!((path.len(), value), (4, yes.clone()));
    assert_eq!(solve_through_kings(&cycle(3, 2)).1, None);
    let empty = KColoring::<KN, _>::with_k(SimpleGraph::new(0, vec![]), 2);
    assert_eq!(solve_through_kings(&empty).1, yes);
    let no_colors = KColoring::<KN, _>::with_k(SimpleGraph::new(2, vec![]), 0);
    assert_eq!(solve_through_kings(&no_colors).1, None);

    let (path, value) = solve_through_kings(&SubsetSum::new(vec![1u32, 2], 2u32));
    assert_eq!((path.len(), value), (4, yes.clone()));
    assert_eq!(
        solve_through_kings(&SubsetSum::new(vec![2u32], 3u32)).1,
        None
    );
    let no_items = SubsetSum::new(Vec::<u32>::new(), 1u32);
    assert_eq!(solve_through_kings(&no_items).1, None);

    let (path, value) = solve_through_kings(&Partition::new(vec![1, 1]).unwrap());
    assert_eq!(path[1], "SubsetSum");
    assert_eq!(value, yes);
    let unbalanced = Partition::new(vec![1, 3]).unwrap();
    assert_eq!(solve_through_kings(&unbalanced).1, None);
    let odd = Partition::new(vec![1, 2]).unwrap();
    assert_eq!(solve_through_kings(&odd).1, None);

    let tiling = |tiles| SquareTiling::new(2, tiles, 2);
    let checkerboard = vec![(0, 1, 1, 0), (1, 0, 0, 1)];
    let (path, value) = solve_through_kings(&tiling(checkerboard));
    assert_eq!((path.len(), value), (4, yes.clone()));
    assert_eq!(solve_through_kings(&tiling(vec![(0, 0, 0, 1)])).1, None);

    let planar = |n, clauses: &[&[i64]]| Planar3Satisfiability::new(n, cnf(clauses));
    let (path, value) = solve_through_kings(&planar(3, &[&[1, 2, 3], &[-1, -2, 3]]));
    assert_eq!(path[1], "KSatisfiability");
    assert_eq!(value, yes);
    assert_eq!(
        solve_through_kings(&planar(1, &[&[1, 1, 1], &[-1, -1, -1]])).1,
        None
    );
}
