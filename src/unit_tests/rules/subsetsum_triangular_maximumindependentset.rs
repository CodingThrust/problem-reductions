use super::*;
use crate::models::algebraic::{ILP, LinearConstraint, ObjectiveSense};
use crate::rules::AggregateReductionResult;
use crate::rules::adder_layout::maximizing_patterns;
use crate::solvers::ILPSolver;
use crate::topology::Graph;
use crate::traits::Problem;
use crate::types::{Max, Or};
use std::collections::BTreeSet;

fn reduce(source: &SubsetSum) -> ReductionSubsetSumToTriangularMIS {
    ReduceTo::<Target>::reduce_to(source).unwrap()
}

fn has_solution(sizes: &[u32], target: u32) -> bool {
    (0..1u32 << sizes.len()).any(|mask| {
        sizes
            .iter()
            .enumerate()
            .filter(|&(i, _)| mask >> i & 1 == 1)
            .map(|(_, &size)| size)
            .sum::<u32>()
            == target
    })
}

/// A maximum independent set, from a binary program with one row per triangle and
/// per edge outside every triangle.
fn solve_lattice(target: &Target) -> Vec<bool> {
    let n = target.num_vertices();
    let mut neighbors = vec![BTreeSet::new(); n];
    for (u, v) in target.graph().edges() {
        neighbors[u].insert(v);
        neighbors[v].insert(u);
    }
    let mut rows = Vec::new();
    for u in 0..n {
        for &v in neighbors[u].range(u + 1..) {
            let common: Vec<usize> = neighbors[u].intersection(&neighbors[v]).copied().collect();
            if common.is_empty() {
                rows.push(vec![u, v]);
            }
            rows.extend(common.into_iter().filter(|&w| w > v).map(|w| vec![u, v, w]));
        }
    }
    let constraints = rows
        .into_iter()
        .map(|row| LinearConstraint::le(row.into_iter().map(|v| (v, 1)).collect(), 1))
        .collect();
    let objective = (0..n).map(|v| (v, 1)).collect();
    let program = ILP::<bool>::new(n, constraints, objective, ObjectiveSense::Maximize).unwrap();
    ILPSolver::new()
        .solve(&program)
        .unwrap()
        .iter()
        .map(|&value| value == 1)
        .collect()
}

/// Solve the target exactly and check the threshold, the answer and the decoding.
fn check_closed_loop(sizes: &[u32], target: u32) {
    let source = SubsetSum::new(sizes.to_vec(), target);
    let reduction = reduce(&source);
    let lattice = ReductionResult::target_problem(&reduction);
    let witness = solve_lattice(lattice);
    let value = lattice.evaluate(&witness).unwrap();
    let size = value.0.unwrap();
    assert!(size <= reduction.threshold, "{sizes:?} -> {target}");
    let answer = has_solution(sizes, target);
    assert_eq!(
        reduction.extract_value(value),
        Or(answer),
        "{sizes:?} -> {target}"
    );
    if answer {
        let selection = reduction.extract_solution(&witness).unwrap();
        assert_eq!(source.evaluate(&selection).unwrap(), Or(true));
    } else {
        assert!(reduction.extract_solution(&witness).is_err());
    }
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_closed_loop() {
    for (sizes, target) in [
        (vec![1, 1, 1], 1),
        (vec![1, 1, 2], 3),
        (vec![2, 2, 2], 3),
        (vec![3, 1, 2], 7),
        (vec![3, 3, 3], 0),
    ] {
        check_closed_loop(&sizes, target);
    }
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_closed_loop_even_rows() {
    // Four items exercise the even-length parity path.
    check_closed_loop(&[1, 2, 1, 3], 5);
    check_closed_loop(&[2, 2, 2, 2], 3);
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_comparator() {
    for target in 0..8 {
        for first in 1..4 {
            check_closed_loop(&[first], target);
            for second in 1..4 {
                check_closed_loop(&[first, second], target);
            }
        }
    }
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_no_items() {
    for (target, answer) in [(0u32, true), (3, false)] {
        let reduction = reduce(&SubsetSum::new(Vec::<u32>::new(), target));
        let lattice = ReductionResult::target_problem(&reduction);
        assert_eq!(lattice.num_vertices(), 0);
        let value = lattice.evaluate(&vec![]).unwrap();
        assert_eq!(reduction.extract_value(value), Or(answer));
        assert_eq!(reduction.extract_solution(&vec![]).is_ok(), answer);
    }
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_gadgets() {
    type Relation = fn(u32) -> bool;
    let relations: [(&Gadget, Relation); 4] = [
        (&FULL_ADDER, |p| {
            let [a, b, c, d, e, f] = [0, 1, 2, 3, 4, 5].map(|k| p >> k & 1);
            e == 1 - f && a + b + (1 - c) == (1 - d) + 2 * f
        }),
        (&PARITY, |p| p.count_ones() % 2 == 0),
        (&CROSSING, |p| {
            p & 1 == p >> 1 & 1 && p >> 2 & 1 != p >> 3 & 1
        }),
        (&TAP, |p| p == 0b0011 || p == 0b1100),
    ];
    for (gadget, relation) in relations {
        let (patterns, score) = maximizing_patterns(Lattice::Triangular, gadget);
        let pins = gadget.art.chars().filter(char::is_ascii_uppercase).count();
        let expected: Vec<u32> = (0..1u32 << pins).filter(|&p| relation(p)).collect();
        assert_eq!(patterns, expected, "{}", gadget.art);
        assert_eq!(score as usize, gadget.bound);
    }
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_positions() {
    // Library adjacency of converted positions is axial adjacency, also after an
    // even column shift.
    for x in -3..=3 {
        for y in -3..=3 {
            for (dx, dy) in (-2..=2)
                .flat_map(|dx| (-2..=2).map(move |dy| (dx, dy)))
                .filter(|&d| d != (0, 0))
            {
                let (p, q) = ((x, y), (x + dx, y + dy));
                let graph = TriangularSubgraph::new(vec![position(p), position(q)]);
                let shifted = TriangularSubgraph::new(
                    [p, q]
                        .map(|s| {
                            let (row, col) = position(s);
                            (row + 5, col - 4)
                        })
                        .to_vec(),
                );
                let expected = usize::from(Lattice::Triangular.adjacent(p, q));
                assert_eq!(graph.num_edges(), expected, "{p:?} {q:?}");
                assert_eq!(shifted.num_edges(), expected, "{p:?} {q:?}");
            }
        }
    }
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_double_cover() {
    // First, middle and last rows of both parities, first, middle and last columns
    // with odd and even bit lengths, and both values of every item and target bit.
    for rows in 3..=6 {
        for bits in 1..=4 {
            let full = (1u32 << bits) - 1;
            let alternating = 0xaaaa & full;
            for items in [[full, 0], [0, full]] {
                let sizes: Vec<BigUint> = (0..rows).map(|i| BigUint::from(items[i % 2])).collect();
                for target in [alternating, full ^ alternating] {
                    let (layout, readout) =
                        adder_layout(&sizes, &BigUint::from(target), bits as i64);
                    assert!(layout.is_double_cover(), "{rows} rows, {bits} bits");
                    assert_eq!(layout.bound % 2, 0);
                    let sites: BTreeSet<Site> = layout.sites().into_iter().collect();
                    assert!(readout.iter().all(|site| sites.contains(site)));
                }
            }
        }
    }
}

fn check_size(sizes: &[u64], target: u64) -> usize {
    let source = SubsetSum::new(sizes.to_vec(), target);
    let reduction = reduce(&source);
    let lattice = ReductionResult::target_problem(&reduction);
    let n = sizes.len() as i64;
    let b = source.max_numeric_magnitude_bits() as i64;
    let vertices = lattice.num_vertices() as i64;
    let (expected, threshold) = if n <= 2 {
        (68 * b + 92, 34 * b + 46)
    } else {
        let w = sizes
            .iter()
            .map(|size| i64::from(size.count_ones()))
            .sum::<i64>();
        let h = i64::from(target.count_ones());
        let r = n * (b % 2);
        let e = (r + w + h) % 2;
        let p = n * b;
        let twice = 196 * p - 16 * b + 48 * n + 19 * w + r - 50 - h + e;
        (
            222 * p - 22 * b + 41 * n + 20 * w + r - 51 - h + e,
            twice / 2,
        )
    };
    assert_eq!(vertices, expected, "{sizes:?} -> {target}");
    assert_eq!(reduction.threshold, threshold, "{sizes:?} -> {target}");
    assert!(vertices <= 242 * n * b + 42 * n + 68 * b + 92);
    lattice.num_vertices()
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_size() {
    let mut seed = 7u64;
    let mut next = |limit: u64| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) % limit
    };
    for _ in 0..40 {
        let n = 1 + next(7);
        let sizes: Vec<u64> = (0..n).map(|_| 1 + next((1 << 6) - 1)).collect();
        // Targets beyond the sum of all sizes need more bits than every item.
        let target = next(1 << 8);
        check_size(&sizes, target);
    }
    assert_eq!(check_size(&[1, 2], 2), 228);
    assert_eq!(check_size(&[3, 5, 6], 7), 2124);
    assert_eq!(check_size(&[3, 5, 6], 8), 2768);
    // Repeated items, a zero target, and a target overflowing the item bit length.
    check_size(&[1, 1, 1], 0);
    check_size(&[5, 5, 5, 5], 10);
    check_size(&[3, 3, 3], 40);
    // The benchmark inputs, drawn in sequence from the same generator.
    let mut seed = 7u64;
    let mut next = |limit: u64| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) % limit
    };
    let mut counts = Vec::new();
    for (n, b) in [
        (4, 3),
        (8, 3),
        (16, 3),
        (32, 3),
        (64, 3),
        (8, 6),
        (16, 6),
        (8, 12),
        (4, 24),
    ] {
        let sizes: Vec<u64> = (0..n).map(|_| 1 + next((1 << b) - 1)).collect();
        let target = (1 << b) - 1 - next(1 << (b - 1));
        if (n, b) == (64, 3) || (n, b) == (4, 24) {
            counts.push(check_size(&sizes, target));
        }
    }
    assert_eq!(counts, [47_313, 22_068]);
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_edges() {
    for (sizes, target) in [(vec![3u32, 5, 6], 8u32), (vec![1, 2], 2)] {
        let reduction = reduce(&SubsetSum::new(sizes, target));
        let lattice = ReductionResult::target_problem(&reduction);
        let degrees = (0..lattice.num_vertices()).map(|v| lattice.graph().neighbors(v).len());
        assert!(degrees.max().unwrap() <= 5);
        assert!(lattice.num_edges() <= 3 * lattice.num_vertices());
        assert!(
            lattice
                .graph()
                .positions()
                .iter()
                .all(|&(r, c)| r >= 0 && c >= 0)
        );
    }
}

#[test]
fn test_subsetsum_to_triangular_maximumindependentset_extraction() {
    let source = SubsetSum::new(vec![1u32, 1, 2], 3u32);
    let reduction = reduce(&source);
    let lattice = ReductionResult::target_problem(&reduction);
    let n = lattice.num_vertices();
    // The empty set is independent but far below the threshold.
    assert!(reduction.extract_solution(&vec![false; n]).is_err());
    // Two adjacent sites are not independent.
    let (u, v) = lattice.graph().edges()[0];
    let mut adjacent_pair = vec![false; n];
    adjacent_pair[u] = true;
    adjacent_pair[v] = true;
    assert!(reduction.extract_solution(&adjacent_pair).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    assert_eq!(
        reduction.extract_value(Max(Some(reduction.threshold - 1))),
        Or(false)
    );
    assert_eq!(reduction.extract_value(Max(None)), Or(false));

    let mut witness = solve_lattice(lattice);
    let selection = reduction.extract_solution(&witness).unwrap();
    assert_eq!(source.evaluate(&selection).unwrap(), Or(true));
    // Dropping one site leaves an independent set below the threshold.
    let occupied = witness.iter().position(|&s| s).unwrap();
    witness[occupied] = false;
    assert!(reduction.extract_solution(&witness).is_err());
}
