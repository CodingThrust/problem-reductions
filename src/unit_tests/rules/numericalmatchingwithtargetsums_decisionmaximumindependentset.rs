use super::*;
use crate::rules::test_helpers::{
    assert_feasibility_equivalence, assert_parameter_predictions,
    assert_satisfaction_round_trip_from_satisfaction_target, maximum_independent_set_by_ilp,
};
use crate::solvers::BruteForce;
use crate::topology::Graph;
use crate::traits::Problem;

fn reduce(source: &NumericalMatchingWithTargetSums) -> ReductionNMTSToDecisionMIS {
    ReduceTo::<DecisionMis>::reduce_to(source).unwrap()
}

fn example() -> NumericalMatchingWithTargetSums {
    NumericalMatchingWithTargetSums::new(vec![1, 2, 3], vec![1, 2, 3], vec![3, 4, 5])
}

/// Every vector of length `len` over `values`.
fn vectors(len: usize, values: &[i64]) -> Vec<Vec<i64>> {
    (0..len).fold(vec![vec![]], |prefixes, _| {
        prefixes
            .iter()
            .flat_map(|prefix| {
                values.iter().map(move |&value| {
                    let mut next = prefix.clone();
                    next.push(value);
                    next
                })
            })
            .collect()
    })
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_closed_loop() {
    let source = example();
    let reduction = reduce(&source);
    assert_satisfaction_round_trip_from_satisfaction_target(
        &source,
        &reduction,
        "NumericalMatchingWithTargetSums->DecisionMIS closed loop",
    );
    assert_eq!(
        reduction
            .extract_solution(&vec![true, false, false, false, true, true, false])
            .unwrap(),
        vec![1, 2, 0]
    );
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_exhaustive() {
    let (mut feasible, mut infeasible) = (0, 0);
    let mut check = |source: NumericalMatchingWithTargetSums| {
        let reduction = reduce(&source);
        assert_parameter_predictions(&source, &reduction);
        // Dense conflict graphs are decided by ILP instead of target brute force.
        let feasible_source = if reduction.target_problem().inner().graph().num_vertices() > 11 {
            let independent =
                maximum_independent_set_by_ilp(reduction.target_problem().inner().graph());
            let certifies = reduction.target_problem().evaluate(&independent).unwrap().0;
            assert_eq!(
                certifies,
                BruteForce::new().solve(&source).unwrap().is_some()
            );
            if certifies {
                let matching = reduction.extract_solution(&independent).unwrap();
                assert!(source.evaluate(&matching).unwrap().0);
            }
            certifies
        } else {
            assert_feasibility_equivalence(&source, &reduction)
        };
        if feasible_source {
            feasible += 1;
        } else {
            infeasible += 1;
        }
    };
    // m = 1 and m = 2 over small sizes, and m = 3 over sizes {0, 1}, targets {0, 1, 2}.
    for (m, sizes, targets) in [
        (1, vec![-1, 0, 2], vec![-1, 0, 1, 2, 4]),
        (2, vec![0, 1, 2], vec![0, 1, 2, 3, 4]),
        (3, vec![0, 1], vec![0, 1, 2]),
    ] {
        for x in vectors(m, &sizes) {
            for y in vectors(m, &sizes) {
                for b in vectors(m, &targets) {
                    check(NumericalMatchingWithTargetSums::new(
                        x.clone(),
                        y.clone(),
                        b,
                    ));
                }
            }
        }
    }
    assert!(feasible > 100 && infeasible > 1000);
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_structure() {
    let reduction = reduce(&example());
    let target = reduction.target_problem();
    assert_eq!(*target.bound(), 3);
    let graph = target.inner().graph();
    // Triples (0,1,0), (0,2,1), (1,0,0), (1,1,1), (1,2,2), (2,0,1), (2,1,2).
    assert_eq!(graph.num_vertices(), 7);
    assert!(graph.has_edge(0, 1)); // share x index 0
    assert!(graph.has_edge(0, 2)); // share target index 0
    assert!(graph.has_edge(0, 6)); // share y index 1
    assert!(!graph.has_edge(0, 4));
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_extreme_values() {
    // Sums of extreme i64 values are compared exactly.
    let source = NumericalMatchingWithTargetSums::new(
        vec![i64::MAX, i64::MIN],
        vec![i64::MAX, i64::MIN],
        vec![-1, -1],
    );
    let reduction = reduce(&source);
    assert_eq!(reduction.target_problem().inner().graph().num_vertices(), 4);
    assert!(assert_feasibility_equivalence(&source, &reduction));
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_infeasible() {
    // Pair sums are 2, 3, 3, 4; the targets need 2 twice.
    let source = NumericalMatchingWithTargetSums::new(vec![1, 2], vec![1, 2], vec![2, 2]);
    let reduction = reduce(&source);
    assert!(BruteForce::new().solve(&source).unwrap().is_none());
    assert!(
        BruteForce::new()
            .find_all_witnesses(reduction.target_problem())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_rejects_shared_index() {
    let reduction = reduce(&example());
    // (0,1,0) and (1,0,0) both use target index 0.
    let mut config = vec![false; 7];
    for piece in [0, 2, 6] {
        config[piece] = true;
    }
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_rejects_partial_matching()
{
    let reduction = reduce(&example());
    let mut config = vec![false; 7];
    config[0] = true;
    config[4] = true;
    assert!(reduction.extract_solution(&config).is_err());
}

#[test]
fn test_numericalmatchingwithtargetsums_to_decisionmaximumindependentset_rejects_wrong_length() {
    let reduction = reduce(&example());
    assert!(reduction.extract_solution(&vec![true; 3]).is_err());
}
