use super::*;
use crate::rules::AggregateReductionResult;
use crate::solvers::{BruteForce, ILPSolver};
use crate::traits::Problem;
use std::collections::BTreeSet;

const NEIGHBORS: [Axial; 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

fn neighbors(sites: &[Axial]) -> Vec<Vec<usize>> {
    sites
        .iter()
        .map(|&(q, r)| {
            (0..sites.len())
                .filter(|&v| NEIGHBORS.contains(&(sites[v].0 - q, sites[v].1 - r)))
                .collect()
        })
        .collect()
}

/// Maximum independent set size with some vertices forced in or out.
fn max_independent(adjacency: &[Vec<usize>], fixed: &[Option<bool>]) -> Option<usize> {
    fn search(adjacency: &[Vec<usize>], state: &mut [Option<bool>], v: usize) -> usize {
        if v == state.len() {
            return 0;
        }
        let blocked = adjacency[v].iter().any(|&u| state[u] == Some(true));
        let mut best = 0;
        if state[v] != Some(false) && !blocked {
            let previous = state[v].replace(true);
            best = 1 + search(adjacency, state, v + 1);
            state[v] = previous;
        }
        if state[v] != Some(true) {
            let previous = state[v].replace(false);
            best = best.max(search(adjacency, state, v + 1));
            state[v] = previous;
        }
        best
    }
    let conflict = (0..fixed.len())
        .any(|v| fixed[v] == Some(true) && adjacency[v].iter().any(|&u| fixed[u] == Some(true)));
    let mut state = fixed.to_vec();
    (!conflict).then(|| search(adjacency, &mut state, 0))
}

/// Best logical cell state with exactly the pins in `pins`.
fn logical_max(pins: u8, pin_conflict: bool) -> Option<u32> {
    (0u8..64)
        .filter(|&state| state & 0b1111 == pins && logical_independent(state, pin_conflict))
        .map(u8::count_ones)
        .max()
}

#[test]
fn test_crossing_gadgets_replace_their_logical_cells() {
    for gadget in [&CROSSING, &CROSSING_EDGE] {
        let adjacency = neighbors(gadget.core);
        let physical = |pins: u8| {
            let mut fixed = vec![None; gadget.core.len()];
            for (pin, slot) in fixed.iter_mut().enumerate().take(4) {
                *slot = Some(pins >> pin & 1 == 1);
            }
            max_independent(&adjacency, &fixed)
        };
        let offset = u32::try_from(gadget.offset).unwrap();
        // Copy paths enter a cell with both pins of a channel selected or neither.
        for pins in [0b0000, 0b0101, 0b1010, 0b1111] {
            if let Some(logical) = logical_max(pins, gadget.pin_conflict) {
                let physical = u32::try_from(physical(pins).unwrap()).unwrap();
                assert_eq!(physical, logical + offset, "pins {pins:04b}");
            }
        }
        // Any physical state fits a logical state with a subset of its pins.
        for pins in 0u8..16 {
            let Some(physical) = physical(pins) else {
                continue;
            };
            let logical = (0u8..16)
                .filter(|&subset| subset & !pins == 0)
                .filter_map(|subset| logical_max(subset, gadget.pin_conflict))
                .max()
                .unwrap();
            assert!(u32::try_from(physical).unwrap() <= logical + offset);
        }
    }
}

fn source(n: usize, edges: &[(usize, usize)]) -> MaximumIndependentSet<SimpleGraph, One> {
    MaximumIndependentSet::new(SimpleGraph::new(n, edges.to_vec()), vec![One; n])
}

fn all_graphs(n: usize) -> impl Iterator<Item = Vec<(usize, usize)>> {
    let pairs: Vec<_> = (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
        .collect();
    (0..1usize << pairs.len()).map(move |mask| {
        (0..pairs.len())
            .filter(|&k| mask >> k & 1 == 1)
            .map(|k| pairs[k])
            .collect()
    })
}

/// The physical graph is exactly the cores, copy paths, bridges and turns, and
/// its size matches the closed formulas.
fn check_layout(n: usize, edges: &[(usize, usize)]) {
    let problem = source(n, edges);
    let reduction = ReduceTo::<Target>::reduce_to(&problem).unwrap();
    let layout = &reduction.layout;
    let target = ReductionResult::target_problem(&reduction);
    let positions = target.graph().positions();
    assert_eq!(
        positions.iter().collect::<BTreeSet<_>>().len(),
        positions.len()
    );
    assert!(positions.iter().all(|&(row, col)| row >= 0 && col >= 0));

    let mut expected = BTreeSet::new();
    for cell in &layout.cells {
        let core = &layout.sites[cell.base..cell.base + cell.len];
        for (u, near) in neighbors(core).into_iter().enumerate() {
            expected.extend(
                near.into_iter()
                    .map(|v| (cell.base + u.min(v), cell.base + u.max(v))),
            );
        }
    }
    let mut on_paths = BTreeSet::new();
    for path in &layout.paths {
        assert_eq!(path.len() % 2, 1);
        for (position, node) in path.iter().enumerate() {
            if let Node::Site(site) = *node {
                assert!(on_paths.insert(site));
                let is_pin = layout
                    .cells
                    .iter()
                    .any(|cell| (cell.base..cell.base + 4).contains(&site));
                assert!(!is_pin || position % 2 == 0, "pins sit at even positions");
            }
        }
        for pair in path.windows(2) {
            if let [Node::Site(u), Node::Site(v)] = *pair {
                expected.insert((u.min(v), u.max(v)));
            }
        }
    }
    let interior: usize = layout.cells.iter().map(|cell| cell.len - 4).sum();
    assert_eq!(on_paths.len() + interior, layout.sites.len());

    let axial = neighbors(&layout.sites);
    let measured: BTreeSet<_> = Graph::edges(target.graph())
        .into_iter()
        .map(|(u, v)| (u.min(v), u.max(v)))
        .collect();
    let lattice: BTreeSet<_> = (0..axial.len())
        .flat_map(|u| {
            axial[u]
                .iter()
                .filter(move |&&v| u < v)
                .map(move |&v| (u, v))
        })
        .collect();
    assert_eq!(measured, lattice, "offset coordinates preserve adjacency");
    assert_eq!(measured, expected, "only intended contacts");

    if n >= 2 {
        let e = edges.len();
        let x = n * (n - 1) / 2 - e;
        assert_eq!(target.num_vertices(), 43 * x + 33 * e + 11 * n - 24);
        assert_eq!(measured.len(), 61 * x + 39 * e + 10 * n - 24);
        assert_eq!(layout.offset(), 19 * x + 16 * e + 5 * n - 12);
    }
}

#[test]
fn test_crossing_lattice_layout() {
    for n in 0..=4 {
        for edges in all_graphs(n) {
            check_layout(n, &edges);
        }
    }
    check_layout(6, &[(0, 2), (1, 2), (1, 5), (2, 3), (3, 4), (0, 5)]);
    check_layout(7, &[(0, 6), (1, 3), (2, 3), (3, 4), (4, 5), (5, 6), (2, 6)]);
}

/// Solve a lattice instance exactly through its plain graph.
fn solve_lattice(target: &Target) -> Vec<bool> {
    let graph = SimpleGraph::new(target.num_vertices(), Graph::edges(target.graph()));
    let plain = MaximumIndependentSet::new(graph, vec![One; target.num_vertices()]);
    ILPSolver::new().solve(&plain).unwrap()
}

#[test]
fn test_maximumindependentset_to_triangular_one_closed_loop() {
    let cases: [(usize, &[(usize, usize)]); 5] = [
        (3, &[(0, 1), (1, 2)]),
        (3, &[(0, 1), (1, 2), (0, 2)]),
        (4, &[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]),
        (4, &[(0, 3)]),
        (5, &[(0, 1), (1, 2), (2, 3), (3, 4), (0, 4)]),
    ];
    for (n, edges) in cases {
        let problem = source(n, edges);
        let reduction = ReduceTo::<Target>::reduce_to(&problem).unwrap();
        let target = ReductionResult::target_problem(&reduction);
        let witness = solve_lattice(target);
        let alpha = BruteForce::new().solve(&problem).unwrap().unwrap();
        let alpha = problem.evaluate(&alpha).unwrap();
        let lattice = target.evaluate(&witness).unwrap();
        assert_eq!(reduction.extract_value(lattice), alpha);
        let decoded = reduction.extract_solution(&witness).unwrap();
        assert_eq!(problem.evaluate(&decoded).unwrap(), alpha);
    }
}

#[test]
fn test_maximumindependentset_to_triangular_one_registered_solver() {
    let problem = source(3, &[(0, 1), (1, 2)]);
    let reduction = ReduceTo::<Target>::reduce_to(&problem).unwrap();
    let target = ReductionResult::target_problem(&reduction);
    assert_eq!(
        (target.num_vertices(), reduction.layout.offset()),
        (118, 54)
    );
    let witness = ILPSolver::new().solve(target).unwrap();
    assert_eq!(target.evaluate(&witness).unwrap(), Max(Some(56)));
    assert_eq!(
        reduction.extract_solution(&witness).unwrap(),
        vec![true, false, true]
    );
}

/// Every maximum independent set of a one-cell lattice decodes to a maximum
/// source set, including those with dominated pin states.
#[test]
fn test_crossing_lattice_decodes_every_optimum() {
    fn optima(adjacency: &[Vec<usize>], best: usize) -> Vec<Vec<bool>> {
        fn search(
            adjacency: &[Vec<usize>],
            chosen: &mut Vec<bool>,
            count: usize,
            best: usize,
            found: &mut Vec<Vec<bool>>,
        ) {
            let v = chosen.len();
            if count + adjacency.len().saturating_sub(v) < best {
                return;
            }
            if v == adjacency.len() {
                found.push(chosen.clone());
                return;
            }
            if !adjacency[v].iter().any(|&u| u < v && chosen[u]) {
                chosen.push(true);
                search(adjacency, chosen, count + 1, best, found);
                chosen.pop();
            }
            chosen.push(false);
            search(adjacency, chosen, count, best, found);
            chosen.pop();
        }
        let mut found = Vec::new();
        search(adjacency, &mut Vec::new(), 0, best, &mut found);
        found
    }
    // The nonedge cell has a unique optimum, the edge cell 28.
    for (edges, count) in [(vec![], 1), (vec![(0, 1)], 28)] {
        let problem = source(2, &edges);
        let reduction = ReduceTo::<Target>::reduce_to(&problem).unwrap();
        let adjacency = neighbors(&reduction.layout.sites);
        let best = max_independent(&adjacency, &vec![None; adjacency.len()]).unwrap();
        let alpha = 2 - edges.len();
        assert_eq!(best, alpha + reduction.layout.offset());
        let all = optima(&adjacency, best);
        assert_eq!(all.len(), count);
        for witness in all {
            let decoded = reduction.extract_solution(&witness).unwrap();
            assert_eq!(decoded.iter().filter(|&&x| x).count(), alpha);
            assert!(problem.evaluate(&decoded).unwrap().0.is_some());
        }
    }
}

#[test]
fn test_maximumindependentset_to_triangular_one_rejects() {
    let problem = source(3, &[(0, 1), (1, 2)]);
    let reduction = ReduceTo::<Target>::reduce_to(&problem).unwrap();
    let target = ReductionResult::target_problem(&reduction);
    let n = target.num_vertices();
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());

    let mut adjacent = vec![false; n];
    let (u, v) = Graph::edges(target.graph())[0];
    adjacent[u] = true;
    adjacent[v] = true;
    assert!(reduction.extract_solution(&adjacent).is_err());

    // An empty selection leaves every cell below its offset.
    assert!(reduction.extract_solution(&vec![false; n]).is_err());

    // Vertex 1 is outside the unique maximum set {0, 2}; dropping a selected
    // non-pin site of its copy path leaves the path short.
    let mut witness = solve_lattice(target);
    let layout = &reduction.layout;
    let site = layout.paths[1]
        .iter()
        .find_map(|&node| match node {
            Node::Site(site)
                if witness[site]
                    && layout
                        .cells
                        .iter()
                        .all(|cell| !(cell.base..cell.base + 4).contains(&site)) =>
            {
                Some(site)
            }
            _ => None,
        })
        .unwrap();
    witness[site] = false;
    assert!(reduction.extract_solution(&witness).is_err());

    assert_eq!(reduction.extract_value(Max(Some(56))), Max(Some(2)));
    assert_eq!(reduction.extract_value(Max(None)), Max(None));
}

#[test]
fn test_maximumindependentset_to_triangular_one_small_sources() {
    let empty = ReduceTo::<Target>::reduce_to(&source(0, &[])).unwrap();
    assert_eq!(ReductionResult::target_problem(&empty).num_vertices(), 0);
    assert_eq!(empty.extract_solution(&vec![]).unwrap(), Vec::<bool>::new());

    let single = ReduceTo::<Target>::reduce_to(&source(1, &[])).unwrap();
    assert_eq!(
        ReductionResult::target_problem(&single).graph().positions(),
        &[(0, 0)]
    );
    assert_eq!(single.extract_solution(&vec![true]).unwrap(), vec![true]);
    assert_eq!(single.extract_value(Max(Some(1))), Max(Some(1)));
}
