use super::*;
use crate::models::misc::ThreePartition;
use crate::models::set::ThreeDimensionalMatching;
use crate::rules::ReduceTo;
use crate::solvers::BruteForce;
use crate::traits::Problem;
use std::collections::HashSet;

type Triple = (usize, usize, usize);

fn reduce(
    universe_size: usize,
    triples: &[Triple],
) -> (
    ThreeDimensionalMatching,
    ReductionThreeDimensionalMatchingToThreePartition,
) {
    let source = ThreeDimensionalMatching::new(universe_size, triples.to_vec());
    let reduction =
        ReduceTo::<ThreePartition>::reduce_to(&source).expect("reduction should succeed");
    (source, reduction)
}

/// Forward construction from the proof: selected triples use the flagged
/// vertex copies and connector flag 1, unselected triples use unflagged
/// copies and connector flag 0, and the complementary connectors join P.
fn build_target_witness(source: &ThreeDimensionalMatching, selected: &[bool]) -> Vec<usize> {
    let q = source.universe_size();
    let mut flagged = vec![vec![None; q]; 3];
    let mut unflagged = vec![vec![Vec::new(); q]; 3];
    for (triple, &(i, j, k)) in source.triples().iter().enumerate() {
        for (part, vertex) in [i, j, k].into_iter().enumerate() {
            let item = 9 * triple + part;
            if flagged[part][vertex].is_none() {
                flagged[part][vertex] = Some(item);
            } else {
                unflagged[part][vertex].push(item);
            }
        }
    }

    let mut witness = vec![usize::MAX; 9 * source.num_triples()];
    for (triple, &(i, j, k)) in source.triples().iter().enumerate() {
        let s = usize::from(selected[triple]);
        let mut copy = |part: usize, vertex: usize| {
            if s == 1 {
                flagged[part][vertex].take()
            } else {
                unflagged[part][vertex].pop()
            }
            .expect("a perfect matching leaves a copy for each vertex")
        };
        let (u_item, v_item, w_item) = (copy(0, i), copy(1, j), copy(2, k));
        let base = 9 * triple;
        let (uvx, why, xyp) = (3 * triple, 3 * triple + 1, 3 * triple + 2);
        for (item, group) in [
            (u_item, uvx),
            (v_item, uvx),
            (base + 4 + s, uvx),
            (w_item, why),
            (base + 3, why),
            (base + 6 + s, why),
            (base + 4 + (1 - s), xyp),
            (base + 6 + (1 - s), xyp),
            (base + 8, xyp),
        ] {
            witness[item] = group;
        }
    }
    witness
}

/// Exhaustive 3-partition search with memoization of failed remainders.
fn find_partition(target: &ThreePartition) -> Option<Vec<usize>> {
    fn search(
        sizes: &[i64],
        bound: i64,
        order: &[usize],
        witness: &mut [usize],
        next_group: usize,
        failed: &mut HashSet<Vec<i64>>,
    ) -> bool {
        let rest: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&item| witness[item] == usize::MAX)
            .collect();
        let Some((&first, others)) = rest.split_first() else {
            return true;
        };
        let remainder: Vec<i64> = rest.iter().map(|&item| sizes[item]).collect();
        if failed.contains(&remainder) {
            return false;
        }
        let mut tried = HashSet::new();
        for (a, &x) in others.iter().enumerate() {
            for &y in &others[a + 1..] {
                if sizes[first] + sizes[x] + sizes[y] != bound
                    || !tried.insert((sizes[x], sizes[y]))
                {
                    continue;
                }
                for item in [first, x, y] {
                    witness[item] = next_group;
                }
                if search(sizes, bound, order, witness, next_group + 1, failed) {
                    return true;
                }
                for item in [first, x, y] {
                    witness[item] = usize::MAX;
                }
            }
        }
        failed.insert(remainder);
        false
    }

    let sizes = target.sizes();
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&item| std::cmp::Reverse(sizes[item]));
    let mut witness = vec![usize::MAX; sizes.len()];
    search(
        sizes,
        target.bound(),
        &order,
        &mut witness,
        0,
        &mut HashSet::new(),
    )
    .then_some(witness)
}

/// Check that `witness` is feasible and decodes to a perfect matching.
fn assert_round_trip(
    source: &ThreeDimensionalMatching,
    reduction: &ReductionThreeDimensionalMatchingToThreePartition,
    witness: &Vec<usize>,
) -> Vec<bool> {
    assert!(reduction.target_problem().evaluate(witness).unwrap().0);
    let extracted = reduction.extract_solution(witness).unwrap();
    assert!(source.evaluate(&extracted).unwrap().0);
    extracted
}

const ISSUE_EXAMPLE: [Triple; 3] = [(0, 0, 0), (0, 0, 1), (1, 1, 1)];

#[test]
fn test_threedimensionalmatching_to_threepartition_closed_loop() {
    let (source, reduction) = reduce(2, &ISSUE_EXAMPLE);
    let witness = build_target_witness(&source, &[true, false, true]);
    assert_eq!(
        assert_round_trip(&source, &reduction, &witness),
        vec![true, false, true]
    );
}

#[test]
fn test_threedimensionalmatching_to_threepartition_issue_example_sizes() {
    let (_, reduction) = reduce(2, &ISSUE_EXAMPLE);
    let target = reduction.target_problem();
    // S = 128q^3 + 81 = 1105 and B = 3S.
    assert_eq!(target.bound(), 3315);
    assert_eq!(
        target.sizes(),
        &[
            1132, 1130, 1110, 1109, 1069, 1053, 1080, 1096, 1166, //
            1124, 1122, 1238, 981, 1069, 1053, 1080, 1096, 1166, //
            1164, 1194, 1254, 885, 973, 957, 1176, 1192, 1166,
        ]
    );
    assert_eq!(target.num_groups(), 9);
}

#[test]
fn test_threedimensionalmatching_to_threepartition_decodes_exchanged_rows() {
    // The issue's witness: the W items of triples 1 and 2 swap rows, so group
    // members do not all come from one source triple.
    let (source, reduction) = reduce(2, &ISSUE_EXAMPLE);
    let witness = vec![
        0, 0, 1, 1, 2, 0, 2, 1, 2, 3, 3, 7, 4, 3, 5, 4, 5, 5, 6, 6, 4, 7, 8, 6, 8, 7, 8,
    ];
    assert_eq!(
        assert_round_trip(&source, &reduction, &witness),
        vec![true, false, true]
    );
    // Group labels carry no meaning.
    let relabeled = witness.iter().map(|&group| (group + 4) % 9).collect();
    assert_eq!(
        reduction.extract_solution(&relabeled).unwrap(),
        vec![true, false, true]
    );
}

#[test]
fn test_threedimensionalmatching_to_threepartition_structure_and_bounds() {
    for (q, triples) in [
        (1, vec![(0, 0, 0)]),
        (2, ISSUE_EXAMPLE.to_vec()),
        (
            3,
            vec![(0, 1, 2), (1, 2, 0), (2, 0, 1), (0, 0, 0), (2, 2, 2)],
        ),
    ] {
        let (source, reduction) = reduce(q, &triples);
        let target = reduction.target_problem();
        let m = triples.len();
        let q = i128::try_from(q).unwrap();
        let bound = i128::from(target.bound());
        assert_eq!(target.num_elements(), 9 * m);
        assert_eq!(target.num_groups(), 3 * m);
        assert_eq!(bound, 384 * q * q * q + 243);
        let total: i128 = target.sizes().iter().map(|&size| i128::from(size)).sum();
        assert_eq!(total, i128::try_from(3 * m).unwrap() * bound);
        assert!(
            target
                .sizes()
                .iter()
                .all(|&size| 4 * i128::from(size) > bound && 2 * i128::from(size) < bound)
        );
        let q = u64::try_from(source.universe_size()).unwrap();
        assert!(target.max_numeric_magnitude_bits() <= 3 * q + 10);
    }
}

#[test]
fn test_threedimensionalmatching_to_threepartition_exhaustive_q2() {
    // All covered simple instances with q = 2 and 2..=5 triples.
    let all: Vec<Triple> = (0..8).map(|t| (t & 1, (t >> 1) & 1, t >> 2)).collect();
    let (mut yes, mut no) = (0, 0);
    for mask in 0u32..256 {
        let triples: Vec<Triple> = all
            .iter()
            .enumerate()
            .filter(|&(t, _)| mask >> t & 1 == 1)
            .map(|(_, &triple)| triple)
            .collect();
        let covered = (0..3).all(|part| {
            let coords: HashSet<usize> = triples.iter().map(|&(i, j, k)| [i, j, k][part]).collect();
            coords.len() == 2
        });
        if !(2..=5).contains(&triples.len()) || !covered {
            continue;
        }
        let (source, reduction) = reduce(2, &triples);
        let source_feasible = BruteForce::new().solve(&source).unwrap().is_some();
        match find_partition(reduction.target_problem()) {
            Some(witness) => {
                assert!(source_feasible, "{triples:?}");
                assert_round_trip(&source, &reduction, &witness);
                yes += 1;
            }
            None => {
                assert!(!source_feasible, "{triples:?}");
                no += 1;
            }
        }
    }
    assert_eq!((yes, no), (138, 18));
}

#[test]
fn test_threedimensionalmatching_to_threepartition_covered_no_instance() {
    // Every triple has even coordinate sum; a perfect matching would sum to 3.
    let (source, reduction) = reduce(2, &[(0, 0, 0), (0, 1, 1), (1, 0, 1)]);
    assert!(BruteForce::new().solve(&source).unwrap().is_none());
    assert_eq!(reduction.target_problem().num_elements(), 27);
    assert!(find_partition(reduction.target_problem()).is_none());
}

#[test]
fn test_threedimensionalmatching_to_threepartition_single_and_repeated_triples() {
    for copies in [1, 3] {
        let (source, reduction) = reduce(1, &vec![(0, 0, 0); copies]);
        for chosen in 0..copies {
            let selected: Vec<bool> = (0..copies).map(|triple| triple == chosen).collect();
            let witness = build_target_witness(&source, &selected);
            assert_eq!(assert_round_trip(&source, &reduction, &witness), selected);
        }
        let witness = find_partition(reduction.target_problem()).unwrap();
        assert_round_trip(&source, &reduction, &witness);
    }
}

#[test]
fn test_threedimensionalmatching_to_threepartition_equal_size_exchanges() {
    let triples = [(0, 0, 0), (0, 1, 1), (1, 0, 0), (1, 1, 1), (1, 1, 1)];
    let (source, reduction) = reduce(2, &triples);
    let target = reduction.target_problem();
    for matching in [
        [true, false, false, true, false],
        [false, true, true, false, false],
        [true, false, false, false, true],
    ] {
        let mut witness = build_target_witness(&source, &matching);
        let mut exchanges = 0;
        // Cumulative equal-size exchanges keep a valid partition while moving
        // vertex copies and connectors between rows.
        for left in 0..target.num_elements() {
            for right in left + 1..target.num_elements() {
                if target.sizes()[left] == target.sizes()[right] && witness[left] != witness[right]
                {
                    witness.swap(left, right);
                    assert_round_trip(&source, &reduction, &witness);
                    exchanges += 1;
                }
            }
        }
        assert!(exchanges > 0);
    }
}

#[test]
fn test_threedimensionalmatching_to_threepartition_empty_and_uncovered() {
    let entry = crate::rules::registry::reduction_entries()
        .into_iter()
        .find(|e| {
            e.source_name == ThreeDimensionalMatching::NAME && e.target_name == ThreePartition::NAME
        })
        .unwrap();
    let contract = entry.parameter_contract().unwrap();
    let transform = contract.transform().unwrap();
    for (q, triples) in [(0, vec![]), (1, vec![]), (2, vec![(0, 0, 0), (0, 1, 1)])] {
        let (source, reduction) = reduce(q, &triples);
        let target = reduction.target_problem();
        let predicted = transform.evaluate(&source.parameters()).unwrap();
        let measured = target.parameters();
        for field in [
            "num_elements",
            "num_groups",
            "bound",
            "max_numeric_magnitude_bits",
        ] {
            assert!(measured.get(field).unwrap() <= predicted.get(field).unwrap());
        }
        if q == 0 {
            assert_eq!(target.sizes(), &[1, 1, 1]);
            crate::rules::test_helpers::assert_satisfaction_round_trip_from_satisfaction_target(
                &source,
                &reduction,
                "empty matching domain",
            );
        } else {
            assert_eq!(target.sizes(), &[6, 6, 6, 6, 7, 9]);
            assert_eq!(target.bound(), 20);
            assert!(BruteForce::new().solve(&source).unwrap().is_none());
            assert!(BruteForce::new().solve(target).unwrap().is_none());
        }
    }
}

#[test]
fn test_threedimensionalmatching_to_threepartition_rejects_invalid_partitions() {
    let (source, reduction) = reduce(2, &ISSUE_EXAMPLE);
    let valid = build_target_witness(&source, &[true, false, true]);
    assert!(reduction.extract_solution(&vec![]).is_err());
    let mut out_of_range = valid.clone();
    out_of_range[0] = reduction.target_problem().num_groups();
    assert!(reduction.extract_solution(&out_of_range).is_err());
    assert!(reduction.extract_solution(&vec![0; valid.len()]).is_err());
    // Exchanging a U item with a V item of different size breaks two sums.
    let mut wrong_sum = valid;
    wrong_sum.swap(0, 10);
    assert!(reduction.extract_solution(&wrong_sum).is_err());
}

#[test]
fn test_threedimensionalmatching_to_threepartition_overflow_is_structured() {
    // q = 10^4 overflows the target total 3mB; q = 3 * 10^5 overflows B.
    for q in [10_000, 300_000] {
        let source = ThreeDimensionalMatching::new(q, (0..q).map(|i| (i, i, i)).collect());
        assert!(matches!(
            ReduceTo::<ThreePartition>::reduce_to(&source),
            Err(crate::rules::ReductionError::IntegerOverflow { .. })
        ));
    }
}
