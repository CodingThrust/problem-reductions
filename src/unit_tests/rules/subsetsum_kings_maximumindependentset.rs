use super::*;
use crate::rules::AggregateReductionResult;
use crate::solvers::ILPSolver;
use crate::traits::Problem;
use crate::types::{Max, Or};

fn reduce(source: &SubsetSum) -> ReductionSubsetSumToKingsMIS {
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

/// Solve the target exactly and check the threshold, the answer and the decoding.
fn check_closed_loop(sizes: &[u32], target: u32) {
    let source = SubsetSum::new(sizes.to_vec(), target);
    let reduction = reduce(&source);
    let kings = ReductionResult::target_problem(&reduction);
    let witness = ILPSolver::new().solve(kings).unwrap();
    let value = kings.evaluate(&witness).unwrap();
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
fn test_subsetsum_to_kings_maximumindependentset_closed_loop() {
    for (sizes, target) in [
        (vec![1, 1, 1], 1),
        (vec![1, 1, 2], 3),
        (vec![2, 2, 2], 3),
        (vec![3, 1, 2], 7),
        // Four items exercise the even-length parity path.
        (vec![1, 2, 1, 3], 5),
        (vec![2, 2, 2, 2], 3),
    ] {
        check_closed_loop(&sizes, target);
    }
}

#[test]
fn test_subsetsum_to_kings_maximumindependentset_comparator() {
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
fn test_subsetsum_to_kings_maximumindependentset_no_items() {
    for (target, answer) in [(0u32, true), (3, false)] {
        let reduction = reduce(&SubsetSum::new(Vec::<u32>::new(), target));
        assert_eq!(
            ReductionResult::target_problem(&reduction).num_vertices(),
            0
        );
        let value = ReductionResult::target_problem(&reduction)
            .evaluate(&vec![])
            .unwrap();
        assert_eq!(reduction.extract_value(value), Or(answer));
        assert_eq!(reduction.extract_solution(&vec![]).is_ok(), answer);
    }
}

/// Maximum independent set of the sites in `mask`, by branching on the lowest site.
fn max_independent(mask: u64, neighbors: &[u64]) -> u32 {
    if mask == 0 {
        return 0;
    }
    let v = mask.trailing_zeros() as usize;
    let rest = mask & !(1 << v);
    max_independent(rest, neighbors).max(1 + max_independent(rest & !neighbors[v], neighbors))
}

/// The pin patterns (bit k for the k-th letter in alphabetical order) of maximum
/// score, and that score.
fn maximizing_patterns(gadget: &Gadget) -> (Vec<u32>, u32) {
    let mut sites: Vec<(Site, Option<char>)> = Vec::new();
    for (y, row) in (0..).zip(gadget.art.lines()) {
        for (x, cell) in (0..).zip(row.chars()) {
            match cell {
                '.' => {}
                'o' => sites.push(((x, y), None)),
                letter => sites.push(((x, y), Some(letter))),
            }
        }
    }
    sites.sort_by_key(|&(_, letter)| letter.is_some());
    let private = sites.iter().filter(|(_, letter)| letter.is_none()).count();
    let mut pins: Vec<(usize, char)> = (private..sites.len())
        .map(|k| (k, sites[k].1.unwrap()))
        .collect();
    pins.sort_by_key(|&(_, letter)| letter);
    let neighbors: Vec<u64> = sites
        .iter()
        .map(|&(p, _)| {
            (0..sites.len())
                .filter(|&k| adjacent(p, sites[k].0))
                .fold(0, |mask, k| mask | 1 << k)
        })
        .collect();
    let mut best = (Vec::new(), 0);
    for pattern in 0..1u32 << pins.len() {
        let occupied = pins
            .iter()
            .enumerate()
            .filter(|&(bit, _)| pattern >> bit & 1 == 1)
            .fold(0u64, |mask, (_, &(k, _))| mask | 1 << k);
        if (0..sites.len()).any(|k| occupied >> k & 1 == 1 && neighbors[k] & occupied != 0) {
            continue;
        }
        let blocked = (0..sites.len())
            .filter(|&k| occupied >> k & 1 == 1)
            .fold(0, |mask, k| mask | neighbors[k]);
        let free = ((1u64 << private) - 1) & !blocked;
        let score = 2 * max_independent(free, &neighbors) + pattern.count_ones();
        if score > best.1 {
            best = (Vec::new(), score);
        }
        if score == best.1 {
            best.0.push(pattern);
        }
    }
    best
}

#[test]
fn test_subsetsum_to_kings_maximumindependentset_gadgets() {
    type Relation = fn(u32) -> bool;
    let relations: [(&Gadget, Relation); 4] = [
        (&FULL_ADDER, |p| {
            let [a, b, c, d, e, f] = [0, 1, 2, 3, 4, 5].map(|k| p >> k & 1);
            e == f && a + b + (1 - c) == (1 - d) + 2 * e
        }),
        (&PARITY, |p| p.count_ones() % 2 == 1),
        (&CROSSING, |p| {
            p & 1 == p >> 1 & 1 && p >> 2 & 1 != p >> 3 & 1
        }),
        (&TAP, |p| p == 0b0011 || p == 0b1100),
    ];
    for (gadget, relation) in relations {
        let (patterns, score) = maximizing_patterns(gadget);
        let pins = gadget.art.chars().filter(char::is_ascii_uppercase).count();
        let expected: Vec<u32> = (0..1u32 << pins).filter(|&p| relation(p)).collect();
        assert_eq!(patterns, expected, "{}", gadget.art);
        assert_eq!(score as usize, gadget.bound);
    }
}

#[test]
fn test_subsetsum_to_kings_maximumindependentset_double_cover() {
    // Every 2 x 2 window of cells, and every tap region with both bit values in the
    // first and later columns, occurs among these inputs.
    for rows in 3..=5 {
        for bits in 1..=4 {
            let full = (1u32 << bits) - 1;
            let alternating = 0xaaaa & full;
            for items in [[full, full], [0, 0], [full, 0], [0, full]] {
                let sizes: Vec<BigUint> = (0..rows).map(|i| BigUint::from(items[i % 2])).collect();
                for target in [full, alternating, full ^ alternating] {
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

#[test]
fn test_subsetsum_to_kings_maximumindependentset_size() {
    let mut seed = 7u64;
    let mut next = |limit: u64| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) % limit
    };
    for _ in 0..40 {
        let n = 3 + next(5) as i64;
        let sizes: Vec<u64> = (0..n).map(|_| 1 + next(1 << 6)).collect();
        let target = next(1 << 7);
        let source = SubsetSum::new(sizes.clone(), target);
        let reduction = reduce(&source);
        let b = source.max_numeric_magnitude_bits() as i64;
        let w = sizes
            .iter()
            .map(|size| i64::from(size.count_ones()))
            .sum::<i64>();
        let h = i64::from(target.count_ones());
        let e = (n + w + h) % 2;
        let l = 40 * (n / 2) + 38 * ((n - 1) / 2);
        let p = n * b;
        let vertices = 147 * p - 10 * b + 4 * n + 8 * w + l - 1 - h + e;
        assert_eq!(
            ReductionResult::target_problem(&reduction).num_vertices() as i64,
            vertices
        );
        assert_eq!(
            2 * reduction.threshold,
            128 * p - 6 * b + 9 * n + 7 * w + l - h + e
        );
        assert!(vertices <= 155 * p + 43 * n + 24 * b + 32);
        if n == 3 {
            // Counting edges is quadratic in the number of sites.
            assert!(ReductionResult::target_problem(&reduction).num_edges() as i64 <= 4 * vertices);
        }
    }
    for sizes in [vec![5u32], vec![5, 9]] {
        let source = SubsetSum::new(sizes, 20u32);
        let reduction = reduce(&source);
        assert_eq!(
            ReductionResult::target_problem(&reduction).num_vertices(),
            24 * 5 + 32
        );
        assert_eq!(reduction.threshold, 12 * 5 + 16);
    }
}

#[test]
fn test_subsetsum_to_kings_maximumindependentset_extraction() {
    let source = SubsetSum::new(vec![1u32, 1, 2], 3u32);
    let reduction = reduce(&source);
    let kings = ReductionResult::target_problem(&reduction);
    let n = kings.num_vertices();
    // The empty set is independent but far below the threshold.
    assert!(reduction.extract_solution(&vec![false; n]).is_err());
    // Two adjacent sites are not independent.
    let mut adjacent_pair = vec![false; n];
    adjacent_pair[0] = true;
    let first = kings.graph().positions()[0];
    let neighbor = kings
        .graph()
        .positions()
        .iter()
        .position(|&q| adjacent(first, q))
        .unwrap();
    adjacent_pair[neighbor] = true;
    assert!(reduction.extract_solution(&adjacent_pair).is_err());
    assert!(reduction.extract_solution(&vec![false; n - 1]).is_err());
    assert_eq!(
        reduction.extract_value(Max(Some(reduction.threshold - 1))),
        Or(false)
    );
    assert_eq!(reduction.extract_value(Max(None)), Or(false));

    let witness = ILPSolver::new().solve(kings).unwrap();
    let selection = reduction.extract_solution(&witness).unwrap();
    assert_eq!(source.evaluate(&selection).unwrap(), Or(true));
}
