use super::*;
use crate::rules::test_helpers::assert_certificates_decode_to_source_solutions;
use crate::rules::test_helpers::max_live_vertices;
use num_bigint::BigUint;

fn check(sizes: &[u32], target: u32) -> bool {
    assert_certificates_decode_to_source_solutions(&SubsetSum::new(sizes.to_vec(), target))
}

#[test]
fn test_subsetsum_to_maximumindependentset_closed_loop() {
    // 3 + 5 = 8, while reaching 7 would need a carry out of the top bit.
    assert!(check(&[3, 5, 6], 8));
    assert!(!check(&[3, 5, 6], 7));
    // Long carry chain, an item wider than the target, and boundary sums.
    assert!(check(&[31, 1, 1], 32));
    assert!(check(&[100, 2, 1], 3));
    assert!(!check(&[1, 1], 3));
    assert!(check(&[1, 3], 0));
    assert!(check(&[], 0));
    assert!(!check(&[], 5));
}

#[test]
fn test_subsetsum_to_maximumindependentset_small_instances() {
    for code in 0..4 * 4 * 4 * 10 {
        let sizes = [code % 4 + 1, code / 4 % 4 + 1, code / 16 % 4 + 1];
        check(&sizes, code / 64);
    }
}

#[test]
fn test_subsetsum_to_maximumindependentset_exceeds_machine_integers() {
    let big = BigUint::from(1u32) << 70u32;
    let source = SubsetSum::new(vec![big.clone(), big.clone()], &big * 2u32);
    assert!(assert_certificates_decode_to_source_solutions(&source));
}

/// The documented numbering keeps at most 8(B + 1) vertices live.
#[test]
fn test_subsetsum_to_maximumindependentset_numbering_is_narrow() {
    let source = SubsetSum::new(vec![3u32, 5, 6, 7, 1, 2], 12u32);
    let reduction =
        ReduceTo::<Decision<MaximumIndependentSet<SimpleGraph, One>>>::reduce_to(&source).unwrap();
    let target = reduction.target_problem();
    assert!(target.num_vertices() > 8 * 5);
    assert!(max_live_vertices(target) <= 8 * 5);
}
